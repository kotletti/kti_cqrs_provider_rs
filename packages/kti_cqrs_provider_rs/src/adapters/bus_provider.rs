use crate::ports::bus_provider_port::BusProviderPort;

pub struct BusProvider<Bus> {
    bus: Bus,
}

impl<Bus> BusProvider<Bus> {
    pub fn new(bus: Bus) -> Self {
        Self { bus }
    }
}

impl<Bus: Send + Sync> BusProviderPort<Bus> for BusProvider<Bus> {
    fn bus(&self) -> &Bus {
        &self.bus
    }
}
