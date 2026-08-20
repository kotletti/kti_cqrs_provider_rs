use std::sync::Arc;

use async_trait::async_trait;
use ioc_container_rs::{
    adapters::di::DI,
    errors::error::Error,
    ports::{adapter_port::AdapterPort, container_port::ContainerPort},
};
use kti_cqrs_rs::ports::{
    bus::{
        command_bus_port::CommandBusPort, event_bus_port::EventBusPort,
        query_bus_port::QueryBusPort, service_bus_port::ServiceBusPort,
    },
    handler::{
        command_handler_port::CommandHandlerPort, event_handler_port::EventHandlerPort,
        query_handler_port::QueryHandlerPort,
    },
};

use super::{
    command_bus_provider::CommandBusProvider, event_bus_provider::EventBusProvider,
    query_bus_provider::QueryBusProvider,
};

pub struct CqrsProvider {
    context: Arc<dyn ContainerPort>,
    command: Arc<CommandBusProvider>,
    query: Arc<QueryBusProvider>,
    event: Arc<EventBusProvider>,
}

pub trait InjectCqrsBus {
    fn inject_cqrs_bus(
        &self,
        context: &Arc<dyn ContainerPort>,
    ) -> Result<Arc<CqrsProvider>, Error> {
        CqrsProvider::get_adapter(context)
    }
}

impl CqrsProvider {
    pub fn new(context: Arc<dyn ContainerPort>) -> Self {
        Self {
            command: Arc::new(CommandBusProvider::new(context.clone())),
            query: Arc::new(QueryBusProvider::new(context.clone())),
            event: Arc::new(EventBusProvider::new(context.clone())),
            context,
        }
    }

    pub fn create_di(di: DI) -> Result<DI, Error> {
        di.bind::<QueryBusProvider>()?
            .bind::<CommandBusProvider>()?
            .bind::<EventBusProvider>()?
            .bind::<CqrsProvider>()
    }

    pub fn get_context(&self) -> Arc<dyn ContainerPort> {
        self.context.clone()
    }
}

impl AdapterPort for CqrsProvider {
    fn construct(context: &Arc<dyn ContainerPort>) -> Result<Arc<Self>, Error> {
        Ok(Arc::new(Self {
            context: context.clone(),
            command: CommandBusProvider::get_adapter(context)?,
            query: QueryBusProvider::get_adapter(context)?,
            event: EventBusProvider::get_adapter(context)?,
        }))
    }
}

#[async_trait]
impl ServiceBusPort for CqrsProvider {
    type Context = Arc<dyn ContainerPort>;

    async fn command<H>(&self, command: H) -> H::Output
    where
        H: CommandHandlerPort<Context = Self::Context> + Send + 'static,
        H::Output: Send + 'static,
    {
        self.command.send(command, self.context.clone()).await
    }

    async fn query<H>(&self, query: H) -> H::Output
    where
        H: QueryHandlerPort<Context = Self::Context> + Send + 'static,
        H::Output: Send + 'static,
    {
        self.query.send(query, self.context.clone()).await
    }

    fn event<H>(&self, event: H)
    where
        H: EventHandlerPort<Context = Self::Context> + Send + 'static,
    {
        let bus = self.event.clone();
        let context = self.context.clone();

        tokio::spawn(async move {
            bus.send(event, context).await;
        });
    }
}

#[cfg(test)]
mod test {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use ioc_container_rs::adapters::{app_context::AppContext, di::DI};
    use tokio::time::{Duration, sleep};

    use super::*;

    struct PingCommand;

    #[async_trait]
    impl CommandHandlerPort for PingCommand {
        type Context = Arc<dyn ContainerPort>;
        type Output = Result<&'static str, Error>;

        async fn execute(&self, _: Self::Context) -> Self::Output {
            Ok("pong")
        }
    }

    struct CountQuery;

    #[async_trait]
    impl QueryHandlerPort for CountQuery {
        type Context = Arc<dyn ContainerPort>;
        type Output = usize;

        async fn execute(&self, _: Self::Context) -> Self::Output {
            42
        }
    }

    struct CountingEvent {
        hits: Arc<AtomicUsize>,
    }

    #[async_trait]
    impl EventHandlerPort for CountingEvent {
        type Context = Arc<dyn ContainerPort>;

        async fn execute(&self, _: Self::Context) -> Result<(), Error> {
            self.hits.fetch_add(1, Ordering::SeqCst);

            Ok(())
        }
    }

    struct FailingEvent;

    #[async_trait]
    impl EventHandlerPort for FailingEvent {
        type Context = Arc<dyn ContainerPort>;

        async fn execute(&self, _: Self::Context) -> Result<(), Error> {
            Err(Error::from("event has failed"))
        }
    }

    fn create_di() -> Result<Arc<dyn ContainerPort>, Error> {
        Ok(CqrsProvider::create_di(DI::new())?.build::<AppContext>())
    }

    async fn wait_for(hits: &Arc<AtomicUsize>, expected: usize) {
        for _ in 0..100 {
            if hits.load(Ordering::SeqCst) == expected {
                return;
            }

            sleep(Duration::from_millis(10)).await;
        }
    }

    #[tokio::test]
    async fn should_resolve_provider_and_buses_from_di() -> Result<(), Error> {
        let di = create_di()?;

        assert!(CqrsProvider::get_adapter(&di).is_ok());
        assert!(CommandBusProvider::get_adapter(&di).is_ok());
        assert!(QueryBusProvider::get_adapter(&di).is_ok());
        assert!(EventBusProvider::get_adapter(&di).is_ok());

        Ok(())
    }

    #[tokio::test]
    async fn should_report_a_bus_missing_from_di() -> Result<(), Error> {
        let di = DI::new().bind::<CqrsProvider>()?.build::<AppContext>();

        let Err(error) = CqrsProvider::get_adapter(&di) else {
            return Err(Error::from("provider without buses must not resolve"));
        };

        assert!(
            error.to_string().contains("CommandBusProvider"),
            "the error must name the missing bus, got: {error}"
        );

        Ok(())
    }

    #[tokio::test]
    async fn should_reuse_the_buses_bound_in_di() -> Result<(), Error> {
        let di = create_di()?;

        let provider = CqrsProvider::get_adapter(&di)?;
        let same = CqrsProvider::get_adapter(&di)?;

        assert!(
            Arc::ptr_eq(&provider, &same),
            "container must cache adapters"
        );

        assert!(
            Arc::ptr_eq(&provider.command, &CommandBusProvider::get_adapter(&di)?),
            "provider must route through the bus bound in the container"
        );

        Ok(())
    }

    #[tokio::test]
    async fn should_return_the_handler_output() -> Result<(), Error> {
        let di = create_di()?;
        let bus = CqrsProvider::get_adapter(&di)?;

        assert_eq!(bus.command(PingCommand).await?, "pong");
        assert_eq!(bus.query(CountQuery).await, 42);

        Ok(())
    }

    #[tokio::test]
    async fn should_execute_event_outside_of_the_caller() -> Result<(), Error> {
        let di = create_di()?;
        let bus = CqrsProvider::get_adapter(&di)?;
        let hits = Arc::new(AtomicUsize::new(0));

        bus.event(CountingEvent { hits: hits.clone() });

        assert_eq!(hits.load(Ordering::SeqCst), 0, "event must not run inline");

        wait_for(&hits, 1).await;

        assert_eq!(hits.load(Ordering::SeqCst), 1);

        Ok(())
    }

    #[tokio::test]
    async fn should_swallow_the_event_error() -> Result<(), Error> {
        let di = create_di()?;
        let bus = CqrsProvider::get_adapter(&di)?;
        let hits = Arc::new(AtomicUsize::new(0));

        bus.event(FailingEvent);
        bus.event(CountingEvent { hits: hits.clone() });

        wait_for(&hits, 1).await;

        assert_eq!(
            hits.load(Ordering::SeqCst),
            1,
            "a failing event must not stop the bus"
        );

        Ok(())
    }

    #[test]
    #[should_panic(expected = "runtime")]
    fn should_panic_when_event_is_sent_without_a_runtime() {
        let di = create_di().expect("Cant create DI");
        let bus = CqrsProvider::get_adapter(&di).expect("Cant resolve CQRS");

        bus.event(FailingEvent);
    }
}
