use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};

use crate::service::health::{Health, HealthService};

pub fn routes(service: HealthService) -> Router {
    Router::new()
        .route("/health", get(health))
        .with_state(service)
}

async fn health(State(service): State<HealthService>) -> Json<Health> {
    Json(service.check())
}
