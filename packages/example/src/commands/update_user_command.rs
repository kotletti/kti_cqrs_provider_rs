use std::sync::Arc;

use async_trait::async_trait;
use ioc_container_rs::{adapters::app_context::AppContext, errors::error::Error};
use kti_cqrs_provider_rs::kti_cqrs_ports_rs::{
    command_port::CommandPort, handler::command_handler_port::CommandHandlerPort,
};

use crate::services::user_service::UserService;

pub struct UpdateUserCommand {
    name: String,
    email: String,
}

impl UpdateUserCommand {
    pub fn new(name: &str, email: &str) -> Self {
        Self {
            name: name.to_string(),
            email: email.to_string(),
        }
    }
}

impl CommandPort for UpdateUserCommand {
    type Output = ();
}

pub struct UpdateUserHandler {
    service: Arc<UserService>,
}

impl UpdateUserHandler {
    pub fn new(service: Arc<UserService>) -> Self {
        Self { service }
    }
}

#[async_trait]
impl CommandHandlerPort<UpdateUserCommand, AppContext> for UpdateUserHandler {
    async fn handle(&self, command: UpdateUserCommand, _: &AppContext) -> Result<(), Error> {
        self.service
            .update_user_email(&command.name, &command.email)
            .await
    }
}
