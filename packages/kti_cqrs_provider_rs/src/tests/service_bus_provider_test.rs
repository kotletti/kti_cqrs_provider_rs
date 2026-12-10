use std::{
    any::TypeId,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use async_trait::async_trait;
use ioc_container_rs::{
    adapters::{
        app_context::AppContext,
        di::{AppDI, DI},
    },
    errors::error::Error,
    ports::{
        adapter_port::AdapterPort,
        container_port::{ContainerStorage, ContainerValue},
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
        bus::query_bus_port::QueryBusPort,
        command_port::CommandPort,
        event_port::EventPort,
        handler::{
            command_handler_port::CommandHandlerPort, event_handler_port::EventHandlerPort,
            query_handler_port::QueryHandlerPort,
        },
        query_port::QueryPort,
    },
};

use crate::{
    adapters::{bus_provider::BusProvider, service_bus_provider::ServiceBusProvider},
    ports::{
        bus_provider_port::BusProviderPort, service_bus_provider_port::ServiceBusProviderPort,
    },
};

#[derive(Default)]
pub struct Counter(AtomicUsize);

impl<Context: ContextResolverPort> AdapterPort<Counter, Context> for Counter {
    async fn construct(_: &Arc<Context>) -> Result<Arc<Counter>, Error> {
        Ok(Arc::new(Counter::default()))
    }
}

pub struct AddCommand(usize);

impl CommandPort for AddCommand {
    type Output = ();
}

pub struct CountQuery;

impl QueryPort for CountQuery {
    type Output = usize;
}

pub struct CountedEvent;

impl EventPort for CountedEvent {}

pub struct AddHandler(Arc<Counter>);

#[async_trait]
impl CommandHandlerPort<AddCommand, AppContext> for AddHandler {
    async fn handle(&self, command: AddCommand, _: &AppContext) -> Result<(), Error> {
        self.0.0.fetch_add(command.0, Ordering::SeqCst);

        Ok(())
    }
}

pub struct CountHandler(Arc<Counter>);

#[async_trait]
impl QueryHandlerPort<CountQuery, AppContext> for CountHandler {
    async fn handle(&self, _: CountQuery, context: &AppContext) -> Result<usize, Error> {
        let count = self.0.0.load(Ordering::SeqCst);

        let bus = context.resolve::<ServiceBusProvider>()?;

        bus.event(CountedEvent).await;

        Ok(count)
    }
}

pub struct CountedHandler;

#[async_trait]
impl EventHandlerPort<CountedEvent, AppContext> for CountedHandler {
    async fn handle(&self, _: CountedEvent, context: &AppContext) -> Result<(), Error> {
        let bus = context.resolve::<ServiceBusProvider>()?;

        bus.command(AddCommand(100)).await
    }
}

pub struct AppCommandBus;

impl<Context: ContextResolverPort> AdapterPort<dyn BusProviderPort<CommandBusAdapter>, Context>
    for AppCommandBus
{
    async fn construct(
        context: &Arc<Context>,
    ) -> Result<Arc<dyn BusProviderPort<CommandBusAdapter>>, Error> {
        let bus = CommandBusAdapter::builder()
            .register(AddHandler(context.resolve()?))
            .build()?;

        Ok(Arc::new(BusProvider::new(bus)))
    }
}

pub struct AppQueryBus;

impl<Context: ContextResolverPort> AdapterPort<dyn BusProviderPort<QueryBusAdapter>, Context>
    for AppQueryBus
{
    async fn construct(
        context: &Arc<Context>,
    ) -> Result<Arc<dyn BusProviderPort<QueryBusAdapter>>, Error> {
        let bus = QueryBusAdapter::builder()
            .register(CountHandler(context.resolve()?))
            .build()?;

        Ok(Arc::new(BusProvider::new(bus)))
    }
}

pub struct AppEventBus;

impl<Context: ContextResolverPort> AdapterPort<dyn BusProviderPort<EventBusAdapter>, Context>
    for AppEventBus
{
    async fn construct(
        _: &Arc<Context>,
    ) -> Result<Arc<dyn BusProviderPort<EventBusAdapter>>, Error> {
        let bus = EventBusAdapter::builder()
            .register(CountedHandler)
            .build()?;

        Ok(Arc::new(BusProvider::new(bus)))
    }
}

async fn create_di() -> Result<Arc<AppContext>, Error> {
    let di = AppDI::default().bind::<Counter, Counter>();

    ServiceBusProvider::bind::<AppCommandBus, AppQueryBus, AppEventBus>(di)
        .build()
        .await
}

#[tokio::test]
async fn should_send_command_and_query_through_provider() -> Result<(), Error> {
    let context = create_di().await?;

    let bus = context.resolve::<ServiceBusProvider>()?;

    bus.command(AddCommand(2)).await?;

    assert_eq!(bus.query(CountQuery).await?, 2);

    Ok(())
}

#[tokio::test]
async fn should_use_any_bus_from_handler() -> Result<(), Error> {
    let context = create_di().await?;

    let bus = context.resolve::<ServiceBusProvider>()?;

    assert_eq!(bus.query(CountQuery).await?, 0);
    assert_eq!(bus.query(CountQuery).await?, 100);

    Ok(())
}

#[tokio::test]
async fn should_resolve_single_bus() -> Result<(), Error> {
    let context = create_di().await?;

    let queries = context.resolve::<dyn BusProviderPort<QueryBusAdapter>>()?;

    assert_eq!(queries.bus().send(CountQuery, context.as_ref()).await?, 0);

    Ok(())
}

pub struct PlainQuery;

impl QueryPort for PlainQuery {
    type Output = ();
}

pub struct PlainHandler;

#[async_trait]
impl QueryHandlerPort<PlainQuery> for PlainHandler {
    async fn handle(&self, _: PlainQuery, _: &()) -> Result<(), Error> {
        Ok(())
    }
}

pub struct PlainQueryBus;

impl<Context: ContextResolverPort> AdapterPort<dyn BusProviderPort<QueryBusAdapter>, Context>
    for PlainQueryBus
{
    async fn construct(
        _: &Arc<Context>,
    ) -> Result<Arc<dyn BusProviderPort<QueryBusAdapter>>, Error> {
        let bus = QueryBusAdapter::builder().register(PlainHandler).build()?;

        Ok(Arc::new(BusProvider::new(bus)))
    }
}

#[tokio::test]
async fn should_not_find_handler_without_app_context() -> Result<(), Error> {
    let context = ServiceBusProvider::bind::<AppCommandBus, PlainQueryBus, AppEventBus>(
        AppDI::default().bind::<Counter, Counter>(),
    )
    .build()
    .await?;

    let bus = context.resolve::<ServiceBusProvider>()?;

    let error = bus.query(PlainQuery).await.unwrap_err().to_string();

    assert!(error.contains("Query handler not found"), "{error}");

    Ok(())
}

#[derive(Default)]
pub struct TenantContext {
    inner: AppContext,
    tenant: &'static str,
}

impl ContextCreationPort for TenantContext {
    fn create(storage: ContainerStorage) -> Self {
        Self {
            inner: AppContext::create(storage),
            tenant: "kotletti",
        }
    }
}

impl ContextReaderPort for TenantContext {
    fn read(&self, key: TypeId, name: &'static str) -> Result<ContainerValue, Error> {
        self.inner.read(key, name)
    }
}

impl ContextWriterPort for TenantContext {
    fn write(&self, key: TypeId, value: ContainerValue) -> Result<(), Error> {
        self.inner.write(key, value)
    }
}

pub struct TenantQuery;

impl QueryPort for TenantQuery {
    type Output = &'static str;
}

pub struct TenantHandler;

#[async_trait]
impl QueryHandlerPort<TenantQuery, TenantContext> for TenantHandler {
    async fn handle(&self, _: TenantQuery, context: &TenantContext) -> Result<&'static str, Error> {
        context.resolve::<ServiceBusProvider<TenantContext>>()?;

        Ok(context.tenant)
    }
}

pub struct TenantQueryBus;

impl<Context: ContextResolverPort> AdapterPort<dyn BusProviderPort<QueryBusAdapter>, Context>
    for TenantQueryBus
{
    async fn construct(
        _: &Arc<Context>,
    ) -> Result<Arc<dyn BusProviderPort<QueryBusAdapter>>, Error> {
        let bus = QueryBusAdapter::builder().register(TenantHandler).build()?;

        Ok(Arc::new(BusProvider::new(bus)))
    }
}

#[tokio::test]
async fn should_work_with_custom_context() -> Result<(), Error> {
    let context = ServiceBusProvider::bind::<AppCommandBus, TenantQueryBus, AppEventBus>(
        DI::<TenantContext>::default().bind::<Counter, Counter>(),
    )
    .build()
    .await?;

    let bus = context.resolve::<ServiceBusProvider<TenantContext>>()?;

    assert_eq!(bus.query(TenantQuery).await?, "kotletti");

    Ok(())
}
