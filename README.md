# CQRS provider with ioc container

### Wires kti_cqrs_rs buses into ioc_container_rs

`ServiceBusProvider` implements `ServiceBusPort` on top of three buses bound in the
container. Each bus is bound behind `BusProviderPort<Bus>`, so it can also be
resolved on its own.

The application builds its buses with the `kti_cqrs_rs` builders and wraps them in
`BusProvider`. Handlers are plain values registered in the bus builder, they are
never bound in the container.

```rust
use kti_cqrs_provider_rs::{
    adapters::bus_provider::BusProvider,
    kti_cqrs_adapters_rs::query_bus_adapter::QueryBusAdapter,
    ports::bus_provider_port::BusProviderPort,
};

pub struct AppQueryBus;

impl<Context: ContextResolverPort> AdapterPort<dyn BusProviderPort<QueryBusAdapter>, Context>
    for AppQueryBus
{
    async fn construct(
        context: &Context,
    ) -> Result<Arc<dyn BusProviderPort<QueryBusAdapter>>, Error> {
        let service = context.resolve::<UserService>()?;

        let bus = QueryBusAdapter::builder()
            .register(GetUserByNameHandler::new(service))
            .build()?;

        Ok(Arc::new(BusProvider::new(bus)))
    }
}
```

`AppCommandBus` and `AppEventBus` are built the same way with
`CommandBusAdapter::builder()` and `EventBusAdapter::builder()`.

Wire it up with `ServiceBusProvider::bind`, then add your own adapters:

```rust
use ioc_container_rs::adapters::{app_context::AppContext, di::AppDI};
use kti_cqrs_provider_rs::adapters::service_bus_provider::ServiceBusProvider;

async fn create_di() -> Result<Arc<AppContext>, Error> {
    let di = AppDI::default().bind::<UserService, UserService>();

    ServiceBusProvider::bind::<AppCommandBus, AppQueryBus, AppEventBus, _>(di)
        .bind::<UserController, UserController>()
        .build()
        .await
}
```

The container builds adapters in bind order, so bind the services the handlers
depend on before `ServiceBusProvider::bind`. Buses are bound as events, commands,
queries: a bus must not depend on another bus.

Simple example (existed in repo)

```rust
pub struct UserController {
    cqrs_bus: Arc<ServiceBusProvider>,
}

impl<Context: ContextResolverPort> AdapterPort<Self, Context> for UserController {
    async fn construct(context: &Context) -> Result<Arc<Self>, Error> {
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

    pub fn update_user_name(&self, current_name: &str, new_name: &str) -> Result<(), Error> {
        let event = RenameUserEvent::new(current_name, new_name);

        self.cqrs_bus.event(event);

        Ok(())
    }
}
```

A query, command or event is a plain message, its handler is a separate type that
receives its dependencies in the constructor:

```rust
impl QueryPort for GetUserByNameQuery {
    type Output = Option<User>;
}

pub struct GetUserByNameHandler {
    service: Arc<UserService>,
}

#[async_trait]
impl QueryHandlerPort<GetUserByNameQuery> for GetUserByNameHandler {
    async fn handle(&self, query: GetUserByNameQuery) -> Result<Option<User>, Error> {
        self.service.get_user_by_name(&query.name).await
    }
}
```

A single bus can be resolved without the facade:

```rust
let queries = context.resolve::<dyn BusProviderPort<QueryBusAdapter>>()?;

let user = queries.bus().send(GetUserByNameQuery::new("Andrey")).await?;
```

`ServiceBusPort::event` is sync and fire-and-forget: the handler is spawned on the
tokio runtime, its error is logged and never returned, so the caller has to run
inside a runtime.
