use std::sync::Arc;

use async_trait::async_trait;
use ioc_container_rs::{
    errors::error::Error,
    ports::{adapter_port::AdapterPort, container_port::ContainerPort},
};
use kti_cqrs_rs::ports::{
    bus::query_bus_port::QueryBusPort, handler::query_handler_port::QueryHandlerPort,
};

pub struct QueryBusProvider {
    context: Arc<dyn ContainerPort>,
}

impl QueryBusProvider {
    pub fn new(context: Arc<dyn ContainerPort>) -> Self {
        Self { context }
    }

    pub fn get_context(&self) -> Arc<dyn ContainerPort> {
        self.context.clone()
    }
}

impl AdapterPort for QueryBusProvider {
    fn construct(context: &Arc<dyn ContainerPort>) -> Result<Arc<Self>, Error> {
        Ok(Arc::new(Self::new(context.clone())))
    }
}

#[async_trait]
impl QueryBusPort for QueryBusProvider {
    async fn send<H>(&self, query: H, context: H::Context) -> H::Output
    where
        H: QueryHandlerPort + Send + 'static,
        H::Context: Send + 'static,
        H::Output: Send + 'static,
    {
        query.execute(context).await
    }
}
