use std::sync::Arc;

use async_trait::async_trait;
use ioc_container_rs::{
    adapters::di::DI,
    errors::error::Error,
    ports::{
        adapter_port::AdapterPort,
        context_port::{ContextReaderPort, ContextResolverPort, ContextWriterPort},
    },
};
use kti_cqrs_rs::{
    adapters::{
        command_bus_adapter::CommandBusAdapter, event_bus_adapter::EventBusAdapter,
        query_bus_adapter::QueryBusAdapter,
    },
    ports::{
        bus::{
            command_bus_port::CommandBusPort, event_bus_port::EventBusPort,
            query_bus_port::QueryBusPort, service_bus_port::ServiceBusPort,
        },
        command_port::CommandPort,
        event_port::EventPort,
        query_port::QueryPort,
    },
};

use crate::ports::bus_provider_port::BusProviderPort;

pub struct ServiceBusProvider<
    CommandBus = CommandBusAdapter,
    QueryBus = QueryBusAdapter,
    EventBus = EventBusAdapter,
> {
    command: Arc<dyn BusProviderPort<CommandBus>>,
    query: Arc<dyn BusProviderPort<QueryBus>>,
    event: Arc<dyn BusProviderPort<EventBus>>,
}

impl ServiceBusProvider {
    pub fn bind<Commands, Queries, Events, Context>(di: DI<Context>) -> DI<Context>
    where
        Commands: AdapterPort<dyn BusProviderPort<CommandBusAdapter>, Context>,
        Queries: AdapterPort<dyn BusProviderPort<QueryBusAdapter>, Context>,
        Events: AdapterPort<dyn BusProviderPort<EventBusAdapter>, Context>,
        Context: ContextReaderPort + ContextWriterPort + ContextResolverPort + Default,
    {
        di.bind::<dyn BusProviderPort<EventBusAdapter>, Events>()
            .bind::<dyn BusProviderPort<CommandBusAdapter>, Commands>()
            .bind::<dyn BusProviderPort<QueryBusAdapter>, Queries>()
            .bind::<ServiceBusProvider, ServiceBusProvider>()
    }
}

impl<Context, CommandBus, QueryBus, EventBus> AdapterPort<Self, Context>
    for ServiceBusProvider<CommandBus, QueryBus, EventBus>
where
    Context: ContextResolverPort,
    CommandBus: CommandBusPort + 'static,
    QueryBus: QueryBusPort + 'static,
    EventBus: EventBusPort + 'static,
{
    async fn construct(context: &Context) -> Result<Arc<Self>, Error> {
        Ok(Arc::new(Self {
            command: context.resolve::<dyn BusProviderPort<CommandBus>>()?,
            query: context.resolve::<dyn BusProviderPort<QueryBus>>()?,
            event: context.resolve::<dyn BusProviderPort<EventBus>>()?,
        }))
    }
}

#[async_trait]
impl<CommandBus, QueryBus, EventBus> ServiceBusPort
    for ServiceBusProvider<CommandBus, QueryBus, EventBus>
where
    CommandBus: CommandBusPort + 'static,
    QueryBus: QueryBusPort + 'static,
    EventBus: EventBusPort + 'static,
{
    async fn command<Command: CommandPort>(
        &self,
        command: Command,
    ) -> Result<Command::Output, Error> {
        self.command.bus().send(command).await
    }

    async fn query<Query: QueryPort>(&self, query: Query) -> Result<Query::Output, Error> {
        self.query.bus().send(query).await
    }

    fn event<Event: EventPort>(&self, event: Event) {
        self.event.bus().send(event);
    }
}
