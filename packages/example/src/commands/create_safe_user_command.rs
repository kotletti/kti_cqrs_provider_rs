use std::sync::Arc;

use crate::{
    queries::get_user_by_name_query::GetUserByNameQuery,
    services::user_service::{InjectUserService, User},
};
use async_trait::async_trait;
use ioc_container_rs::{errors::error::Error, ports::container_port::ContainerPort};
use kti_cqrs_provider_rs::{
    adapters::cqrs_provider::InjectCqrsBus,
    ports::{
        bus::service_bus_port::ServiceBusPort, handler::command_handler_port::CommandHandlerPort,
    },
};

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

impl InjectUserService for CreateSafeUserCommand {}
impl InjectCqrsBus for CreateSafeUserCommand {}

#[async_trait]
impl CommandHandlerPort for CreateSafeUserCommand {
    type Context = Arc<dyn ContainerPort>;
    type Output = Result<(), Error>;

    async fn execute(&self, context: Self::Context) -> Self::Output {
        let service = self.inject_user_service(&context)?;
        let cqrs_bus = self.inject_cqrs_bus(&context)?;

        let check_user_query = GetUserByNameQuery::new(&self.name);

        let user = cqrs_bus.query(check_user_query).await?;

        if user.is_some() {
            return Err("User already exists".into());
        }

        service
            .create_user(User::new(&self.name, &self.email))
            .await
    }
}
