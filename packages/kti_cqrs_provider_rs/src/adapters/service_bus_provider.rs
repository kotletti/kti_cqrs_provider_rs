use std::sync::Arc;

use async_trait::async_trait;
use ioc_container_rs::{
    adapters::{app_context::AppContext, di::DI},
    errors::error::Error,
    ports::{
        adapter_port::AdapterPort,
        context_port::{
            ContextCreationPort, ContextReaderPort, ContextResolverPort, ContextWriterPort,
        },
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

use crate::ports::{
    bus_provider_port::BusProviderPort, service_bus_provider_port::ServiceBusProviderPort,
};

struct Inner<CommandBus = CommandBusAdapter, QueryBus = QueryBusAdapter, EventBus = EventBusAdapter>
{
    command: Arc<dyn BusProviderPort<CommandBus>>,
    query: Arc<dyn BusProviderPort<QueryBus>>,
    event: Arc<dyn BusProviderPort<EventBus>>,
}

pub struct ServiceBusProvider<
    Context = AppContext,
    CommandBus = CommandBusAdapter,
    QueryBus = QueryBusAdapter,
    EventBus = EventBusAdapter,
> {
    inner: Inner<CommandBus, QueryBus, EventBus>,
    context: Arc<Context>,
}

impl<Context> ServiceBusProvider<Context>
where
    Context: ContextCreationPort + ContextReaderPort + ContextWriterPort + Default,
{
    pub fn bind<Commands, Queries, Events>(di: DI<Context>) -> DI<Context>
    where
        Commands: AdapterPort<dyn BusProviderPort<CommandBusAdapter>, Context>,
        Queries: AdapterPort<dyn BusProviderPort<QueryBusAdapter>, Context>,
        Events: AdapterPort<dyn BusProviderPort<EventBusAdapter>, Context>,
    {
        di.bind::<dyn BusProviderPort<EventBusAdapter>, Events>()
            .bind::<dyn BusProviderPort<CommandBusAdapter>, Commands>()
            .bind::<dyn BusProviderPort<QueryBusAdapter>, Queries>()
            .bind::<Self, Self>()
    }
}

#[async_trait]
impl<Context, CommandBus, QueryBus, EventBus> ServiceBusProviderPort
    for ServiceBusProvider<Context, CommandBus, QueryBus, EventBus>
where
    Context: ContextResolverPort,
    CommandBus: CommandBusPort + 'static,
    QueryBus: QueryBusPort + 'static,
    EventBus: EventBusPort + 'static,
{
    async fn command<Command>(&self, command: Command) -> Result<Command::Output, Error>
    where
        Command: CommandPort,
    {
        self.inner.command(command, self.context.as_ref()).await
    }

    async fn query<Query>(&self, query: Query) -> Result<Query::Output, Error>
    where
        Query: QueryPort,
    {
        self.inner.query(query, self.context.as_ref()).await
    }

    async fn event<Event>(&self, event: Event)
    where
        Event: EventPort,
    {
        self.inner.event(event, self.context.as_ref()).await
    }
}

impl<Context, CommandBus, QueryBus, EventBus> AdapterPort<Self, Context>
    for ServiceBusProvider<Context, CommandBus, QueryBus, EventBus>
where
    Context: ContextResolverPort,
    CommandBus: CommandBusPort + 'static,
    QueryBus: QueryBusPort + 'static,
    EventBus: EventBusPort + 'static,
{
    async fn construct(context: &Arc<Context>) -> Result<Arc<Self>, Error> {
        let command = context.resolve::<dyn BusProviderPort<CommandBus>>()?;
        let query = context.resolve::<dyn BusProviderPort<QueryBus>>()?;
        let event = context.resolve::<dyn BusProviderPort<EventBus>>()?;

        Ok(Arc::new(Self {
            inner: Inner {
                command,
                query,
                event,
            },
            context: context.clone(),
        }))
    }
}

#[async_trait]
impl<CommandBus, QueryBus, EventBus> ServiceBusPort for Inner<CommandBus, QueryBus, EventBus>
where
    CommandBus: CommandBusPort + 'static,
    QueryBus: QueryBusPort + 'static,
    EventBus: EventBusPort + 'static,
{
    async fn command<Command, Context>(
        &self,
        command: Command,
        context: &Context,
    ) -> Result<Command::Output, Error>
    where
        Command: CommandPort,
        Context: Send + Sync + 'static,
    {
        self.command.bus().send(command, context).await
    }

    async fn query<Query, Context>(
        &self,
        query: Query,
        context: &Context,
    ) -> Result<Query::Output, Error>
    where
        Query: QueryPort,
        Context: Send + Sync + 'static,
    {
        self.query.bus().send(query, context).await
    }

    async fn event<Event, Context>(&self, event: Event, context: &Context)
    where
        Event: EventPort,
        Context: Send + Sync + 'static,
    {
        self.event.bus().send(event, context).await;
    }
}
