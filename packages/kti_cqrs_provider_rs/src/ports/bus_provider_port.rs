pub trait BusProviderPort<Bus>: Send + Sync {
    fn bus(&self) -> &Bus;
}
