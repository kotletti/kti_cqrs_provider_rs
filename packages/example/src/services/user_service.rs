use std::sync::Arc;

use ioc_container_rs::{
    errors::error::Error,
    ports::{adapter_port::AdapterPort, context_port::ContextResolverPort},
};
use tokio::sync::RwLock;

#[derive(Clone, Debug)]
pub struct User {
    name: String,
    email: String,
}

impl User {
    pub fn new(name: &str, email: &str) -> Self {
        Self {
            name: name.to_string(),
            email: email.to_string(),
        }
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_email(&self) -> &str {
        &self.email
    }
}

pub struct UserService {
    users: RwLock<Vec<User>>,
}

impl<Context: ContextResolverPort> AdapterPort<Self, Context> for UserService {
    async fn construct(_: &Arc<Context>) -> Result<Arc<Self>, Error> {
        Ok(Arc::new(Self::new(vec![])))
    }
}

impl UserService {
    pub fn new(users: Vec<User>) -> Self {
        Self {
            users: RwLock::new(users),
        }
    }

    pub async fn get_user_by_name(&self, name: &str) -> Result<Option<User>, Error> {
        let users = self.users.read().await;

        Ok(users.iter().find(|i| i.name == name).cloned())
    }

    pub async fn create_user(&self, user: User) -> Result<(), Error> {
        self.users.write().await.push(user);

        Ok(())
    }

    pub async fn update_user_email(&self, name: &str, email: &str) -> Result<(), Error> {
        let mut users = self.users.write().await;

        let user = users
            .iter_mut()
            .find(|i| i.name == name)
            .ok_or("Cant find user by name.")?;

        user.email = email.to_string();

        Ok(())
    }

    pub async fn update_user_name(&self, current_name: &str, new_name: &str) -> Result<(), Error> {
        let mut users = self.users.write().await;

        let user = users
            .iter_mut()
            .find(|i| i.name == current_name)
            .ok_or("Cant find user by name.")?;

        user.name = new_name.to_string();

        Ok(())
    }
}
