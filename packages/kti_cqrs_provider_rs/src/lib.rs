pub mod adapters;
pub mod ports;

pub use kti_cqrs_rs::adapters as kti_cqrs_adapters_rs;
pub use kti_cqrs_rs::errors as kti_cqrs_errors_rs;
pub use kti_cqrs_rs::ports as kti_cqrs_ports_rs;

#[cfg(test)]
mod tests;
