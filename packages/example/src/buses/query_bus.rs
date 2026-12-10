use std::sync::Arc;

use ioc_container_rs::{
    errors::error::Error,
    ports::{adapter_port::AdapterPort, context_port::ContextResolverPort},
};
use kti_cqrs_provider_rs::{
    adapters::bus_provider::BusProvider, kti_cqrs_adapters_rs::query_bus_adapter::QueryBusAdapter,
    ports::bus_provider_port::BusProviderPort,
};

use crate::{
    queries::get_user_by_name_query::GetUserByNameHandler, services::user_service::UserService,
};

pub struct AppQueryBus;

impl<Context: ContextResolverPort> AdapterPort<dyn BusProviderPort<QueryBusAdapter>, Context>
    for AppQueryBus
{
    async fn construct(
        context: &Arc<Context>,
    ) -> Result<Arc<dyn BusProviderPort<QueryBusAdapter>>, Error> {
        let service = context.resolve::<UserService>()?;

        let bus = QueryBusAdapter::builder()
            .register(GetUserByNameHandler::new(service))
            .build()?;

        Ok(Arc::new(BusProvider::new(bus)))
    }
}
