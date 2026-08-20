# CQRS provider with ioc container

### Wrapped kti_cqrs_rs via provider for more complex usage

`CqrsProvider` implements `ServiceBusPort` on top of three buses bound in the
container, so a handler is executed with the container itself as its context.

Wire it up with `create_di`, then add your own adapters:

```rust
use ioc_container_rs::adapters::{app_context::AppContext, di::DI};
use kti_cqrs_provider_rs::adapters::cqrs_provider::CqrsProvider;

fn create_di() -> Result<Arc<dyn ContainerPort>, Error> {
    let store = Arc::new(RwLock::new(vec![]));

    let di = CqrsProvider::create_di(DI::new())?
        .bind_instance::<UserService>(Arc::new(UserService::new(store)))?
        .bind::<UserController>()?
        .build::<AppContext>();

    Ok(di)
}
```

Simple example (existed in repo)

```rust
pub struct UserController {
    cqrs_bus: Arc<CqrsProvider>,
}

impl AdapterPort for UserController {
    fn construct(context: &Arc<dyn ContainerPort>) -> Result<Arc<Self>, Error> {
        let cqrs_bus = CqrsProvider::get_adapter(context)?;

        Ok(Arc::new(Self::new(cqrs_bus)))
    }
}

impl UserController {
    pub fn new(cqrs_bus: Arc<CqrsProvider>) -> Self {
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

    pub fn update_user_name(&self, current_name: &str, new_name: &str) {
        let event = RenameUserEvent::new(current_name, new_name);

        self.cqrs_bus.event(event);
    }
}
```

Handlers are taken by value and own their `Output`, so a fallible handler puts a
`Result` into it:

```rust
#[async_trait]
impl QueryHandlerPort for GetUserByNameQuery {
    type Context = Arc<dyn ContainerPort>;
    type Output = Result<Option<User>, Error>;

    async fn execute(&self, context: Self::Context) -> Self::Output {
        let service = self.inject_user_service(&context)?;

        service.get_user_by_name(&self.name).await
    }
}
```

Anything that has to reach the bus from inside a handler can pull it out of the
context through `InjectCqrsBus`:

```rust
impl InjectCqrsBus for CreateSafeUserCommand {}

let cqrs_bus = self.inject_cqrs_bus(&context)?;

let user = cqrs_bus.query(GetUserByNameQuery::new(&self.name)).await?;
```

`ServiceBusPort::event` is sync and fire-and-forget: the handler is spawned on the
tokio runtime, its error is logged and never returned, so the caller has to run
inside a runtime.
