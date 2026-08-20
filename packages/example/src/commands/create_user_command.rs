use std::sync::Arc;

use async_trait::async_trait;
use ioc_container_rs::{errors::error::Error, ports::container_port::ContainerPort};
use kti_cqrs_provider_rs::ports::handler::command_handler_port::CommandHandlerPort;

use crate::services::user_service::{InjectUserService, User};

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

impl InjectUserService for CreateUserCommand {}

#[async_trait]
impl CommandHandlerPort for CreateUserCommand {
    type Context = Arc<dyn ContainerPort>;
    type Output = Result<(), Error>;

    async fn execute(&self, context: Self::Context) -> Self::Output {
        let service = self.inject_user_service(&context)?;

        service
            .create_user(User::new(&self.name, &self.email))
            .await
    }
}
