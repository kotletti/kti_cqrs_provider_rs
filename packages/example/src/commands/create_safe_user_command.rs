use std::sync::Arc;

use async_trait::async_trait;
use ioc_container_rs::{adapters::app_context::AppContext, errors::error::Error};
use kti_cqrs_provider_rs::kti_cqrs_ports_rs::{
    command_port::CommandPort, handler::command_handler_port::CommandHandlerPort,
};

use crate::services::user_service::{User, UserService};

pub struct CreateSafeUserCommand {
    name: String,
    email: String,
}

impl CreateSafeUserCommand {
    pub fn new(name: &str, email: &str) -> Self {
        Self {
            name: name.to_string(),
            email: email.to_string(),
        }
    }
}

impl CommandPort for CreateSafeUserCommand {
    type Output = ();
}

pub struct CreateSafeUserHandler {
    service: Arc<UserService>,
}

impl CreateSafeUserHandler {
    pub fn new(service: Arc<UserService>) -> Self {
        Self { service }
    }
}

#[async_trait]
impl CommandHandlerPort<CreateSafeUserCommand, AppContext> for CreateSafeUserHandler {
    async fn handle(&self, command: CreateSafeUserCommand, _: &AppContext) -> Result<(), Error> {
        if self
            .service
            .get_user_by_name(&command.name)
            .await?
            .is_some()
        {
            return Err("User already exists".into());
        }

        self.service
            .create_user(User::new(&command.name, &command.email))
            .await
    }
}
