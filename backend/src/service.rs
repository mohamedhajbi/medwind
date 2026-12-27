//! Business logic. Uses the repository and knows nothing about HTTP.

use serde::Serialize;

use crate::repository::HealthRepository;

#[derive(Serialize)]
pub struct Health {
    pub status: &'static str,
    pub version: &'static str,
}

#[derive(Clone)]
pub struct HealthService {
    repository: HealthRepository,
}

impl HealthService {
    pub fn new(repository: HealthRepository) -> Self {
        Self { repository }
    }

    pub fn check(&self) -> Health {
        Health {
            status: "ok",
            version: self.repository.version(),
        }
    }
}
