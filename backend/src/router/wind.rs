use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;

use super::error::{ApiError, NO_FORECAST};
use crate::service::wind::WindService;

const JSON: &str = "application/json";
const PNG: &str = "image/png";

// The browser must ask again for the latest run, but it can keep a run's files for an hour.
const ALWAYS_CHECK: &str = "no-cache";
const ONE_HOUR: &str = "public, max-age=3600";

pub fn routes(service: WindService) -> Router {
    Router::new()
        .route("/runs/latest", get(latest_run))
        // axum cannot read "{hour}.png" from a URL, so the file name is split below.
        .route("/wind/{run}/{file}", get(wind_file))
        .route("/wind/point", get(wind_point))
        .with_state(service)
}

async fn latest_run(State(service): State<WindService>) -> Result<impl IntoResponse, ApiError> {
    let json = service
        .latest_run()
        .await?
        .ok_or(ApiError::NotFound(NO_FORECAST))?;
    Ok(([(CONTENT_TYPE, JSON), (CACHE_CONTROL, ALWAYS_CHECK)], json))
}

/// Answers `/wind/20261227_18/24.png` and `/wind/20261227_18/24.json`.
async fn wind_file(
    State(service): State<WindService>,
    Path((run, file)): Path<(String, String)>,
) -> Result<impl IntoResponse, ApiError> {
    let not_found = || ApiError::NotFound("no such wind file");

    let (hour, extension) = file.split_once('.').ok_or_else(not_found)?;
    let hour: u32 = hour.parse().map_err(|_| not_found())?;
    let (content, content_type) = match extension {
        "png" => (service.image(&run, hour).await?, PNG),
        "json" => (service.metadata(&run, hour).await?, JSON),
        _ => return Err(not_found()),
    };

    let bytes = content.ok_or_else(not_found)?;
    Ok((
        [(CONTENT_TYPE, content_type), (CACHE_CONTROL, ONE_HOUR)],
        bytes,
    ))
}

#[derive(Deserialize)]
struct PointQuery {
    lat: f64,
    lon: f64,
    hour: u32,
}

/// Answers `/wind/point?lat=36.8&lon=10.2&hour=24`.
async fn wind_point(
    State(service): State<WindService>,
    query: Result<Query<PointQuery>, QueryRejection>,
) -> Result<impl IntoResponse, ApiError> {
    // Without this, axum answers a bad query with plain text instead of our JSON.
    let Query(place) = query.map_err(|error| ApiError::BadRequest(error.body_text()))?;
    let wind = service.point(place.lat, place.lon, place.hour).await?;
    Ok(([(CACHE_CONTROL, ALWAYS_CHECK)], Json(wind)))
}
