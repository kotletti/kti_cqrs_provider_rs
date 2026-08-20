use std::sync::Arc;

use async_trait::async_trait;
use ioc_container_rs::{
    errors::error::Error,
    ports::{adapter_port::AdapterPort, container_port::ContainerPort},
};
use kti_cqrs_rs::ports::{
    bus::event_bus_port::EventBusPort, handler::event_handler_port::EventHandlerPort,
};

pub struct EventBusProvider {
    context: Arc<dyn ContainerPort>,
}

impl EventBusProvider {
    pub fn new(context: Arc<dyn ContainerPort>) -> Self {
        Self { context }
    }

    pub fn get_context(&self) -> Arc<dyn ContainerPort> {
        self.context.clone()
    }
}

impl AdapterPort for EventBusProvider {
    fn construct(context: &Arc<dyn ContainerPort>) -> Result<Arc<Self>, Error> {
        Ok(Arc::new(Self::new(context.clone())))
    }
}

#[async_trait]
impl EventBusPort for EventBusProvider {
    async fn send<H>(&self, event: H, context: H::Context)
    where
        H: EventHandlerPort + Send + 'static,
        H::Context: Send + 'static,
    {
        if let Err(e) = event.execute(context).await {
            eprintln!("{e}");
        };
    }
}
