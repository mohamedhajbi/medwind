//! The MedWind application, shared by the server, the ingest command and the tests.

mod data_files;
pub mod ingest;
mod repository;
mod router;
mod service;
mod wind_image;

use std::error::Error;
use std::path::PathBuf;

use axum::Router;

use crate::repository::health::HealthRepository;
use crate::repository::wind::WindRepository;
use crate::service::health::HealthService;
use crate::service::wind::WindService;

/// Any kind of error, like Python's `Exception`.
pub type AnyError = Box<dyn Error + Send + Sync>;

/// Any error can be returned with `?`, like letting a Python exception go up.
pub type Result<T> = std::result::Result<T, AnyError>;

/// Connects the layers and returns the app, ready to be served.
pub fn create_app(data_dir: PathBuf) -> Router {
    let health = HealthService::new(HealthRepository);
    let wind = WindService::new(WindRepository::new(data_dir));

    Router::new()
        .merge(router::health::routes(health))
        .merge(router::wind::routes(wind))
}
