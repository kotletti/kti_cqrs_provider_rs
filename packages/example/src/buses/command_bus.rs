use std::sync::Arc;

use ioc_container_rs::{
    errors::error::Error,
    ports::{adapter_port::AdapterPort, context_port::ContextResolverPort},
};
use kti_cqrs_provider_rs::{
    adapters::bus_provider::BusProvider,
    kti_cqrs_adapters_rs::command_bus_adapter::CommandBusAdapter,
    ports::bus_provider_port::BusProviderPort,
};

use crate::{
    commands::{
        create_safe_user_command::CreateSafeUserHandler, create_user_command::CreateUserHandler,
        update_user_command::UpdateUserHandler,
    },
    services::user_service::UserService,
};

pub struct AppCommandBus;

impl<Context: ContextResolverPort> AdapterPort<dyn BusProviderPort<CommandBusAdapter>, Context>
    for AppCommandBus
{
    async fn construct(
        context: &Arc<Context>,
    ) -> Result<Arc<dyn BusProviderPort<CommandBusAdapter>>, Error> {
        let service = context.resolve::<UserService>()?;

        let bus = CommandBusAdapter::builder()
            .register(CreateUserHandler::new(service.clone()))
            .register(UpdateUserHandler::new(service.clone()))
            .register(CreateSafeUserHandler::new(service))
            .build()?;

        Ok(Arc::new(BusProvider::new(bus)))
    }
}
