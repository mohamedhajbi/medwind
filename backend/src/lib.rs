//! The MedWind application, shared by the server and the tests.

pub mod ingest;
mod repository;
mod router;
mod service;

use axum::Router;

use crate::repository::HealthRepository;
use crate::service::HealthService;

/// Connects the layers and returns the app, ready to be served.
pub fn create_app() -> Router {
    let repository = HealthRepository;
    let service = HealthService::new(repository);
    router::create_router(service)
}
