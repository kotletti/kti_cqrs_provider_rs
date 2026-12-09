pub mod buses;
pub mod commands;
pub mod events;
pub mod queries;
pub mod services;

use std::sync::Arc;

use commands::create_safe_user_command::CreateSafeUserCommand;
use commands::create_user_command::CreateUserCommand;
use commands::update_user_command::UpdateUserCommand;
use events::rename_user_event::RenameUserEvent;
use ioc_container_rs::{
    errors::error::Error,
    ports::{adapter_port::AdapterPort, context_port::ContextResolverPort},
};
use kti_cqrs_provider_rs::{
    adapters::service_bus_provider::ServiceBusProvider,
    ports::service_bus_provider_port::ServiceBusProviderPort,
};
use queries::get_user_by_name_query::GetUserByNameQuery;
use services::user_service::User;

pub struct UserController {
    cqrs_bus: Arc<ServiceBusProvider>,
}

impl<Context: ContextResolverPort> AdapterPort<Self, Context> for UserController {
    async fn construct(context: &Arc<Context>) -> Result<Arc<Self>, Error> {
        let cqrs_bus = context.resolve::<ServiceBusProvider>()?;

        Ok(Arc::new(Self::new(cqrs_bus)))
    }
}

impl UserController {
    pub fn new(cqrs_bus: Arc<ServiceBusProvider>) -> Self {
        Self { cqrs_bus }
    }

    pub async fn get_user_by_name(&self, name: &str) -> Result<Option<User>, Error> {
        let query = GetUserByNameQuery::new(name);

        self.cqrs_bus.query(query).await
    }

    pub async fn create_user(&self, name: &str, email: &str) -> Result<(), Error> {
        let command = CreateUserCommand::new(name, email);

        self.cqrs_bus.command(command).await
    }

    pub async fn create_safe_user(&self, name: &str, email: &str) -> Result<(), Error> {
        let command = CreateSafeUserCommand::new(name, email);

        self.cqrs_bus.command(command).await
    }

    pub async fn update_user_email(&self, name: &str, email: &str) -> Result<(), Error> {
        let command = UpdateUserCommand::new(name, email);

        self.cqrs_bus.command(command).await
    }

    pub async fn update_user_name(&self, current_name: &str, new_name: &str) -> Result<(), Error> {
        let event = RenameUserEvent::new(current_name, new_name);

        self.cqrs_bus.event(event).await;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::{sync::Arc, time::Duration};

    use ioc_container_rs::adapters::{app_context::AppContext, di::AppDI};
    use tokio::time::sleep;

    use super::*;
    use crate::{
        buses::{command_bus::AppCommandBus, event_bus::AppEventBus, query_bus::AppQueryBus},
        services::user_service::UserService,
    };

    fn get_users() -> Vec<User> {
        vec![
            User::new("Andrey", "andrey@mail.domain"),
            User::new("Daria", "daria@mail.domain"),
            User::new("Kirill", "kirill@mail.domain"),
        ]
    }

    struct SeededUserService;

    impl<Context: ContextResolverPort> AdapterPort<UserService, Context> for SeededUserService {
        async fn construct(_: &Arc<Context>) -> Result<Arc<UserService>, Error> {
            Ok(Arc::new(UserService::new(get_users())))
        }
    }

    async fn create_di() -> Result<Arc<AppContext>, Error> {
        let di = AppDI::default().bind::<UserService, SeededUserService>();

        ServiceBusProvider::bind::<AppCommandBus, AppQueryBus, AppEventBus>(di)
            .bind::<UserController, UserController>()
            .build()
            .await
    }

    #[tokio::test]
    async fn should_get_user_by_name() -> Result<(), Error> {
        let di = create_di().await?;

        let controller = di.resolve::<UserController>()?;

        let user_name = "Andrey";

        let user = controller
            .get_user_by_name(user_name)
            .await?
            .ok_or("User should be exists")?;

        assert_eq!(user.get_name(), user_name);

        Ok(())
    }

    #[tokio::test]
    async fn should_create_new_user() -> Result<(), Error> {
        let di = create_di().await?;

        let controller = di.resolve::<UserController>()?;

        let user_name = "Rita";
        let user_email = "rita@mail.domain";

        controller.create_user(user_name, user_email).await?;

        let user = controller
            .get_user_by_name(user_name)
            .await?
            .ok_or("User should be exists")?;

        assert_eq!(user.get_name(), user_name);
        assert_eq!(user.get_email(), user_email);

        Ok(())
    }

    #[tokio::test]
    async fn should_be_created_safe_user() -> Result<(), Error> {
        let di = create_di().await?;

        let controller = di.resolve::<UserController>()?;

        let user_name = "Rita";
        let user_email = "rita@mail.domain";

        controller.create_safe_user(user_name, user_email).await?;

        let user = controller
            .get_user_by_name(user_name)
            .await?
            .ok_or("User should be exists")?;

        assert_eq!(user.get_name(), user_name);
        assert_eq!(user.get_email(), user_email);

        Ok(())
    }

    #[tokio::test]
    async fn should_be_not_created_safe_user() -> Result<(), Error> {
        let di = create_di().await?;

        let controller = di.resolve::<UserController>()?;

        let user_name = "Andrey";
        let user_email = "andrey@mail.domain";

        let user_creation = controller.create_safe_user(user_name, user_email).await;

        assert!(user_creation.is_err());

        Ok(())
    }

    #[tokio::test]
    async fn should_update_user_email() -> Result<(), Error> {
        let di = create_di().await?;

        let controller = di.resolve::<UserController>()?;

        let user_name = "Andrey";
        let user_email = "andreyddk@mail.domain";

        controller.update_user_email(user_name, user_email).await?;

        let user = controller
            .get_user_by_name(user_name)
            .await?
            .ok_or("User should be exists")?;

        assert_eq!(user.get_name(), user_name);
        assert_eq!(user.get_email(), user_email);

        Ok(())
    }

    #[tokio::test]
    async fn should_update_user_name_by_event() -> Result<(), Error> {
        let di = create_di().await?;

        let controller = di.resolve::<UserController>()?;

        let current_user_name = "Daria";
        let new_user_name = "Rita";

        controller
            .update_user_name(current_user_name, new_user_name)
            .await?;

        sleep(Duration::from_secs(1)).await;

        let user = controller
            .get_user_by_name(new_user_name)
            .await?
            .ok_or("User should be exists")?;

        assert_eq!(user.get_name(), new_user_name);

        Ok(())
    }

    #[tokio::test]
    async fn should_return_none_for_unknown_user() -> Result<(), Error> {
        let di = create_di().await?;

        let controller = di.resolve::<UserController>()?;

        let user = controller.get_user_by_name("Nobody").await?;

        assert!(user.is_none());

        Ok(())
    }

    #[tokio::test]
    async fn should_fail_updating_unknown_user() -> Result<(), Error> {
        let di = create_di().await?;

        let controller = di.resolve::<UserController>()?;

        let update = controller
            .update_user_email("Nobody", "nobody@mail.domain")
            .await;

        assert!(update.is_err());

        Ok(())
    }
}
