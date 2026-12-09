use std::sync::Arc;

use ioc_container_rs::{
    errors::error::Error,
    ports::{adapter_port::AdapterPort, context_port::ContextResolverPort},
};
use kti_cqrs_provider_rs::{
    adapters::bus_provider::BusProvider, kti_cqrs_adapters_rs::event_bus_adapter::EventBusAdapter,
    ports::bus_provider_port::BusProviderPort,
};

use crate::{events::rename_user_event::RenameUserHandler, services::user_service::UserService};

pub struct AppEventBus;

impl<Context: ContextResolverPort> AdapterPort<dyn BusProviderPort<EventBusAdapter>, Context>
    for AppEventBus
{
    async fn construct(
        context: &Arc<Context>,
    ) -> Result<Arc<dyn BusProviderPort<EventBusAdapter>>, Error> {
        let service = context.resolve::<UserService>()?;

        let bus = EventBusAdapter::builder()
            .register(RenameUserHandler::new(service))
            .build()?;

        Ok(Arc::new(BusProvider::new(bus)))
    }
}
