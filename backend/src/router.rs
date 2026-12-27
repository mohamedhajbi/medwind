//! URLs and JSON responses. The only layer that knows about HTTP.

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};

use crate::service::{Health, HealthService};

pub fn create_router(service: HealthService) -> Router {
    Router::new()
        .route("/health", get(health))
        .with_state(service)
}

async fn health(State(service): State<HealthService>) -> Json<Health> {
    Json(service.check())
}
