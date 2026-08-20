use std::sync::Arc;

use async_trait::async_trait;
use ioc_container_rs::{
    errors::error::Error,
    ports::{adapter_port::AdapterPort, container_port::ContainerPort},
};
use kti_cqrs_rs::ports::{
    bus::command_bus_port::CommandBusPort, handler::command_handler_port::CommandHandlerPort,
};

pub struct CommandBusProvider {
    context: Arc<dyn ContainerPort>,
}

impl CommandBusProvider {
    pub fn new(context: Arc<dyn ContainerPort>) -> Self {
        Self { context }
    }

    pub fn get_context(&self) -> Arc<dyn ContainerPort> {
        self.context.clone()
    }
}

impl AdapterPort for CommandBusProvider {
    fn construct(context: &Arc<dyn ContainerPort>) -> Result<Arc<Self>, Error> {
        Ok(Arc::new(Self::new(context.clone())))
    }
}

#[async_trait]
impl CommandBusPort for CommandBusProvider {
    async fn send<H>(&self, command: H, context: H::Context) -> H::Output
    where
        H: CommandHandlerPort + Send + 'static,
        H::Context: Send + 'static,
        H::Output: Send + 'static,
    {
        command.execute(context).await
    }
}
