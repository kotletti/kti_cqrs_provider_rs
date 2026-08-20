use std::sync::Arc;

use async_trait::async_trait;

use ioc_container_rs::{errors::error::Error, ports::container_port::ContainerPort};
use kti_cqrs_provider_rs::ports::handler::command_handler_port::CommandHandlerPort;

use crate::services::user_service::InjectUserService;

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

impl InjectUserService for UpdateUserCommand {}

#[async_trait]
impl CommandHandlerPort for UpdateUserCommand {
    type Context = Arc<dyn ContainerPort>;
    type Output = Result<(), Error>;

    async fn execute(&self, context: Self::Context) -> Self::Output {
        let service = self.inject_user_service(&context)?;

        service.update_user_email(&self.name, &self.email).await
    }
}
