use std::sync::Arc;

use async_trait::async_trait;
use ioc_container_rs::{errors::error::Error, ports::container_port::ContainerPort};
use kti_cqrs_provider_rs::ports::handler::event_handler_port::EventHandlerPort;

use crate::services::user_service::InjectUserService;

pub struct RenameUserEvent {
    current_name: String,
    new_name: String,
}

impl RenameUserEvent {
    pub fn new(current_name: &str, new_name: &str) -> Self {
        Self {
            current_name: current_name.to_string(),
            new_name: new_name.to_string(),
        }
    }
}

impl InjectUserService for RenameUserEvent {}

#[async_trait]
impl EventHandlerPort for RenameUserEvent {
    type Context = Arc<dyn ContainerPort>;

    async fn execute(&self, context: Self::Context) -> Result<(), Error> {
        let service = self.inject_user_service(&context)?;

        service
            .update_user_name(&self.current_name, &self.new_name)
            .await?;

        Ok(())
    }
}
