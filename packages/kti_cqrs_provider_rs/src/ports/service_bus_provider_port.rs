use async_trait::async_trait;
use kti_cqrs_rs::{
    errors::error::Error,
    ports::{command_port::CommandPort, event_port::EventPort, query_port::QueryPort},
};

#[async_trait]
pub trait ServiceBusProviderPort: Send + Sync {
    async fn command<Command>(&self, command: Command) -> Result<Command::Output, Error>
    where
        Command: CommandPort;

    async fn query<Query>(&self, query: Query) -> Result<Query::Output, Error>
    where
        Query: QueryPort;

    async fn event<Event>(&self, event: Event)
    where
        Event: EventPort;
}
