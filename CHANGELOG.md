# Changelog

## Version 0.5.0 BREAKING CHANGES
* Update `ioc_container_rs` to v0.4.0 & `kti_cqrs_rs` to v0.5.0
* `AdapterPort<Port, Context>` with async `construct(&Arc<Context>)` replaces `get_adapter(...)`
* Replace `CqrsProvider` with `ServiceBusProvider<Context = AppContext, CommandBus, QueryBus, EventBus>`
* Keep the container context in `ServiceBusProvider` and pass it to every handler as `&Context`
* Let any handler send a command, a query or an event: resolve `ServiceBusProvider` from the context
* Add `ServiceBusProviderPort`: `command`, `query` & `event` without a context, the provider adds its own
* Make `ServiceBusProviderPort::event` async, it waits for the handler and logs its error
* Add `BusProviderPort<Bus>` & `BusProvider<Bus>`: each bus is bound and resolved on its own
* Replace `CqrsProvider::create_di(di)` with `ServiceBusProvider::bind::<Commands, Queries, Events>(di)`
* Buses are built by the application with the `kti_cqrs_rs` builders, handlers are not bound in the container
* Support a custom context: `ServiceBusProvider<TenantContext>` over `DI<TenantContext>`
* Remove `InjectCqrsBus`
* Re-export `kti_cqrs_rs::adapters` as `kti_cqrs_adapters_rs`
* Move `tokio` to dev-dependencies
* Migrate the example & tests to the new API, add tests for handlers using other buses & a custom context

## Version 0.4.0 BREAKING CHANGES
* Update `ioc_container_rs` & `kti_cqrs_rs` to the new port based API
* Replace `ContextPort` with `ContainerPort`
* Replace token based `AdapterPort<T>` with `AdapterPort` + `construct(...)`
* `get_adapter(...)` is no longer async
* Buses take handlers by value instead of `Box<dyn ...>`
* Handlers own their `Output`, `Result` is no longer forced
* `ServiceBusPort::event` is sync, the handler is spawned on the tokio runtime
* Move providers from `provider/` to `adapters/`
* Replace `create_cqrs_provider_di(di)` with `CqrsProvider::create_di(di)`
* Add `InjectCqrsBus` to resolve the bus from a context
* Add tests for the provider, the DI wiring and the event dispatch

## Version 0.3.2
* Add derive clone to `CqrsProvider` struct

## Version 0.3.1
* Update `ioc_container_rs` to v0.2.1
* Update `tokio` & `async-trait` deps
* Change tab size `2` -> `4`
* Remove impl `async fn get_adapter(...)` moved to `AdapterPort<T>`

## Version 0.3.0 BREAKING CHANGES
* Update `kti-cqrs-rs` to v0.3.0
* Add events
* Add error handling
* Implement `ServiceBusAdapter`
* Simplify tests & examples

## Version 0.2.0 BREAKING CHANGES
* Update `kti-cqrs-rs` to v0.2.0
* Modify tests
* Refactor provider

## Version 0.1.0 BREAKING CHANGES
* Replace the `std::sync::Mutex` to `tokio::sync::Mutex`
* Modify tests
* Add exports for `kti-cqrs-rs`

## Version 0.0.1
* Implement base logic commands & queries
* Add simple test cases
