use std::sync::Arc;

use async_trait::async_trait;
use ioc_container_rs::{
    adapters::di::AppDI,
    errors::error::Error,
    ports::{adapter_port::AdapterPort, context_port::ContextResolverPort},
};
use kti_cqrs_rs::{
    adapters::{
        command_bus_adapter::CommandBusAdapter, event_bus_adapter::EventBusAdapter,
        query_bus_adapter::QueryBusAdapter,
    },
    ports::{
        bus::{query_bus_port::QueryBusPort, service_bus_port::ServiceBusPort},
        handler::query_handler_port::QueryHandlerPort,
        query_port::QueryPort,
    },
};

use crate::{
    adapters::{bus_provider::BusProvider, service_bus_provider::ServiceBusProvider},
    ports::bus_provider_port::BusProviderPort,
};

pub trait UserServicePort: Send + Sync {
    fn count(&self) -> usize;
}

pub struct UserService(Vec<String>);

impl UserServicePort for UserService {
    fn count(&self) -> usize {
        self.0.len()
    }
}

impl<Context: ContextResolverPort> AdapterPort<dyn UserServicePort, Context> for UserService {
    async fn construct(_: &Context) -> Result<Arc<dyn UserServicePort>, Error> {
        Ok(Arc::new(Self(vec!["Andrey".into(), "Daria".into()])))
    }
}

pub struct GetUsersCountQuery;

impl QueryPort for GetUsersCountQuery {
    type Output = usize;
}

pub struct GetUsersCountHandler(Arc<dyn UserServicePort>);

#[async_trait]
impl QueryHandlerPort<GetUsersCountQuery> for GetUsersCountHandler {
    async fn handle(&self, _: GetUsersCountQuery) -> Result<usize, Error> {
        Ok(self.0.count())
    }
}

pub struct AppQueryBus;

impl<Context: ContextResolverPort> AdapterPort<dyn BusProviderPort<QueryBusAdapter>, Context>
    for AppQueryBus
{
    async fn construct(
        context: &Context,
    ) -> Result<Arc<dyn BusProviderPort<QueryBusAdapter>>, Error> {
        let bus = QueryBusAdapter::builder()
            .register(GetUsersCountHandler(context.resolve()?))
            .build()?;

        Ok(Arc::new(BusProvider::new(bus)))
    }
}

pub struct AppCommandBus;

impl<Context: ContextResolverPort> AdapterPort<dyn BusProviderPort<CommandBusAdapter>, Context>
    for AppCommandBus
{
    async fn construct(_: &Context) -> Result<Arc<dyn BusProviderPort<CommandBusAdapter>>, Error> {
        Ok(Arc::new(BusProvider::new(
            CommandBusAdapter::builder().build()?,
        )))
    }
}

pub struct AppEventBus;

impl<Context: ContextResolverPort> AdapterPort<dyn BusProviderPort<EventBusAdapter>, Context>
    for AppEventBus
{
    async fn construct(_: &Context) -> Result<Arc<dyn BusProviderPort<EventBusAdapter>>, Error> {
        Ok(Arc::new(BusProvider::new(
            EventBusAdapter::builder().build()?,
        )))
    }
}

#[tokio::test]
async fn service_bus_provider() -> Result<(), Error> {
    let di = AppDI::default().bind::<dyn UserServicePort, UserService>();

    let context = ServiceBusProvider::bind::<AppCommandBus, AppQueryBus, AppEventBus, _>(di)
        .build()
        .await?;

    let bus = context.resolve::<ServiceBusProvider>()?;
    assert_eq!(bus.query(GetUsersCountQuery).await?, 2);

    let queries = context.resolve::<dyn BusProviderPort<QueryBusAdapter>>()?;
    assert_eq!(queries.bus().send(GetUsersCountQuery).await?, 2);

    Ok(())
}
