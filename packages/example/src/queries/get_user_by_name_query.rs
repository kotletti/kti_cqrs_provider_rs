use std::sync::Arc;

use async_trait::async_trait;
use ioc_container_rs::{adapters::app_context::AppContext, errors::error::Error};
use kti_cqrs_provider_rs::kti_cqrs_ports_rs::{
    handler::query_handler_port::QueryHandlerPort, query_port::QueryPort,
};

use crate::services::user_service::{User, UserService};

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

impl QueryPort for GetUserByNameQuery {
    type Output = Option<User>;
}

pub struct GetUserByNameHandler {
    service: Arc<UserService>,
}

impl GetUserByNameHandler {
    pub fn new(service: Arc<UserService>) -> Self {
        Self { service }
    }
}

#[async_trait]
impl QueryHandlerPort<GetUserByNameQuery, AppContext> for GetUserByNameHandler {
    async fn handle(
        &self,
        query: GetUserByNameQuery,
        _: &AppContext,
    ) -> Result<Option<User>, Error> {
        self.service.get_user_by_name(&query.name).await
    }
}
