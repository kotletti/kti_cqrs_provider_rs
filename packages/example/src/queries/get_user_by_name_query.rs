use std::sync::Arc;

use async_trait::async_trait;
use ioc_container_rs::{errors::error::Error, ports::container_port::ContainerPort};
use kti_cqrs_provider_rs::ports::handler::query_handler_port::QueryHandlerPort;

use crate::services::user_service::{InjectUserService, User};

pub struct GetUserByNameQuery {
    name: String,
}

impl GetUserByNameQuery {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
        }
    }
}

impl InjectUserService for GetUserByNameQuery {}

#[async_trait]
impl QueryHandlerPort for GetUserByNameQuery {
    type Context = Arc<dyn ContainerPort>;
    type Output = Result<Option<User>, Error>;

    async fn execute(&self, context: Self::Context) -> Self::Output {
        let service = self.inject_user_service(&context)?;

        service.get_user_by_name(&self.name).await
    }
}
