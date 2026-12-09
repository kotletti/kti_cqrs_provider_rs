# CQRS provider with ioc container

### Wires kti_cqrs_rs buses into ioc_container_rs

`ServiceBusProvider` is a single entry point to three buses bound in the container.
Each bus is bound behind `BusProviderPort<Bus>`, so it can also be resolved on its
own.

The provider keeps the container context and passes it to every handler. A handler
receives `&AppContext` and can resolve anything from it, including
`ServiceBusProvider` itself: any handler can send a command, a query or an event.

## Buses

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
        context: &Arc<Context>,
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

## Container

Wire it up with `ServiceBusProvider::bind`, then add your own adapters:

```rust
use ioc_container_rs::adapters::{app_context::AppContext, di::AppDI};
use kti_cqrs_provider_rs::adapters::service_bus_provider::ServiceBusProvider;

async fn create_di() -> Result<Arc<AppContext>, Error> {
    let di = AppDI::default().bind::<UserService, UserService>();

    ServiceBusProvider::bind::<AppCommandBus, AppQueryBus, AppEventBus>(di)
        .bind::<UserController, UserController>()
        .build()
        .await
}
```

The container builds adapters in bind order, so bind the services the handlers
depend on before `ServiceBusProvider::bind`. Buses are bound as events, commands,
queries: a bus must not resolve another bus in `construct`. Handlers use other buses
at call time through the context, see below.

## Handlers

A query, command or event is a plain message, its handler is a separate type that
receives its dependencies in the constructor. Behind the provider every handler
receives the container context:

```rust
use ioc_container_rs::adapters::app_context::AppContext;

impl QueryPort for GetUserByNameQuery {
    type Output = Option<User>;
}

pub struct GetUserByNameHandler {
    service: Arc<UserService>,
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
```

The context gives a handler every other bus:

```rust
#[async_trait]
impl CommandHandlerPort<CreateUserCommand, AppContext> for CreateUserHandler {
    async fn handle(&self, command: CreateUserCommand, context: &AppContext) -> Result<(), Error> {
        let bus = context.resolve::<ServiceBusProvider>()?;

        if bus.query(GetUserByNameQuery::new(&command.name)).await?.is_some() {
            return Err("User already exists".into());
        }

        self.service
            .create_user(User::new(&command.name, &command.email))
            .await?;

        bus.event(UserCreatedEvent::new(&command.name)).await;

        Ok(())
    }
}
```

A handler written for another context, for example `QueryHandlerPort<Query>` with
the default `()`, is not found behind the provider: `send` returns
`Query handler not found`. Name the context of the container in every handler.

The context holds the provider and the provider holds the context, so both live until
the end of the process. Resolve the provider once and keep it as long as the app.

## Sending messages

`ServiceBusProviderPort` sends a message without a context, the provider adds its own:

```rust
use kti_cqrs_provider_rs::ports::service_bus_provider_port::ServiceBusProviderPort;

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
        self.cqrs_bus.query(GetUserByNameQuery::new(name)).await
    }

    pub async fn create_user(&self, name: &str, email: &str) -> Result<(), Error> {
        self.cqrs_bus.command(CreateUserCommand::new(name, email)).await
    }

    pub async fn update_user_name(&self, current_name: &str, new_name: &str) -> Result<(), Error> {
        self.cqrs_bus
            .event(RenameUserEvent::new(current_name, new_name))
            .await;

        Ok(())
    }
}
```

`event` waits for its handler. The error of the handler is logged and not returned.
To send an event without waiting, spawn the call yourself.

A single bus can be resolved without the provider, then the context is passed by the
caller. Pass `context.as_ref()`, not `&context`: `&Arc<AppContext>` is another
context type and the handler is not found.

```rust
let queries = context.resolve::<dyn BusProviderPort<QueryBusAdapter>>()?;

let user = queries
    .bus()
    .send(GetUserByNameQuery::new("Andrey"), context.as_ref())
    .await?;
```

## Custom context

The provider is generic over the context, `AppContext` is the default. With a context
of your own, name it in the provider and in the handlers:

```rust
let context = ServiceBusProvider::bind::<AppCommandBus, AppQueryBus, AppEventBus>(
    DI::<TenantContext>::default().bind::<UserService, UserService>(),
)
.build()
.await?;

let bus = context.resolve::<ServiceBusProvider<TenantContext>>()?;
```

## Example

The complete example with a service, handlers, buses and tests is in
`packages/example`.
