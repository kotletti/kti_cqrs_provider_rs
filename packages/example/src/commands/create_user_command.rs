use std::sync::Arc;

use async_trait::async_trait;
use ioc_container_rs::{adapters::app_context::AppContext, errors::error::Error};
use kti_cqrs_provider_rs::kti_cqrs_ports_rs::{
    command_port::CommandPort, handler::command_handler_port::CommandHandlerPort,
};

use crate::services::user_service::{User, UserService};

pub struct CreateUserCommand {
    name: String,
    email: String,
}

impl CreateUserCommand {
    pub fn new(name: &str, email: &str) -> Self {
        Self {
            name: name.to_string(),
            email: email.to_string(),
        }
    }
}

impl CommandPort for CreateUserCommand {
    type Output = ();
}

pub struct CreateUserHandler {
    service: Arc<UserService>,
}

impl CreateUserHandler {
    pub fn new(service: Arc<UserService>) -> Self {
        Self { service }
    }
}

#[async_trait]
impl CommandHandlerPort<CreateUserCommand, AppContext> for CreateUserHandler {
    async fn handle(&self, command: CreateUserCommand, _: &AppContext) -> Result<(), Error> {
        self.service
            .create_user(User::new(&command.name, &command.email))
            .await
    }
}
