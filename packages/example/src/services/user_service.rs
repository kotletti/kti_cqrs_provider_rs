use std::sync::Arc;

use ioc_container_rs::{
    errors::error::Error,
    ports::{adapter_port::AdapterPort, container_port::ContainerPort},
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

#[derive(Clone)]
pub struct UserService {
    users: Arc<RwLock<Vec<User>>>,
}

impl AdapterPort for UserService {
    fn construct(_: &Arc<dyn ContainerPort>) -> Result<Arc<Self>, Error> {
        Ok(Arc::new(Self::new(Arc::new(RwLock::new(vec![])))))
    }
}

pub trait InjectUserService {
    fn inject_user_service(
        &self,
        context: &Arc<dyn ContainerPort>,
    ) -> Result<Arc<UserService>, Error> {
        UserService::get_adapter(context)
    }
}

impl UserService {
    pub fn new(users: Arc<RwLock<Vec<User>>>) -> Self {
        Self { users }
    }

    pub async fn get_user_by_name(&self, name: &str) -> Result<Option<User>, Error> {
        let users = self.users.read().await;

        let user = users.iter().find(|i| i.name.eq(name)).cloned();

        Ok(user)
    }

    pub async fn create_user(&self, user: User) -> Result<(), Error> {
        let mut users = self.users.write().await;

        users.push(user);

        Ok(())
    }

    pub async fn update_user_email(&self, name: &str, email: &str) -> Result<(), Error> {
        let mut users = self.users.write().await;

        let index = match users.iter().position(|i| i.name == name) {
            Some(r) => r,
            None => return Err("Cant find user by name.".into()),
        };

        users.remove(index);

        users.push(User::new(name, email));

        Ok(())
    }

    pub async fn update_user_name(&self, current_name: &str, new_name: &str) -> Result<(), Error> {
        let mut users = self.users.write().await;

        let index = match users.iter().position(|i| i.name == current_name) {
            Some(r) => r,
            None => return Err("Cant find user by name.".into()),
        };

        let user = users[index].clone();

        users.remove(index);

        users.push(User::new(new_name, user.get_email()));

        Ok(())
    }
}
