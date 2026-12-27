//! Reads data. Knows nothing about HTTP.

#[derive(Clone)]
pub struct HealthRepository;

impl HealthRepository {
    /// The version from Cargo.toml, stored in the program when it is compiled.
    pub fn version(&self) -> &'static str {
        env!("CARGO_PKG_VERSION")
    }
}
