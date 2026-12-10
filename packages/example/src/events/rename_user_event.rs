use std::sync::Arc;

use async_trait::async_trait;
use ioc_container_rs::{adapters::app_context::AppContext, errors::error::Error};
use kti_cqrs_provider_rs::kti_cqrs_ports_rs::{
    event_port::EventPort, handler::event_handler_port::EventHandlerPort,
};

use crate::services::user_service::UserService;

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

impl EventPort for RenameUserEvent {}

pub struct RenameUserHandler {
    service: Arc<UserService>,
}

impl RenameUserHandler {
    pub fn new(service: Arc<UserService>) -> Self {
        Self { service }
    }
}

#[async_trait]
impl EventHandlerPort<RenameUserEvent, AppContext> for RenameUserHandler {
    async fn handle(&self, event: RenameUserEvent, _: &AppContext) -> Result<(), Error> {
        self.service
            .update_user_name(&event.current_name, &event.new_name)
            .await
    }
}
