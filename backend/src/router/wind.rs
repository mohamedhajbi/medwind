use axum::Router;
use axum::extract::{Path, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::IntoResponse;
use axum::routing::get;

use super::error::ApiError;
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
        .with_state(service)
}

async fn latest_run(State(service): State<WindService>) -> Result<impl IntoResponse, ApiError> {
    let json = service
        .latest_run()
        .await?
        .ok_or(ApiError::NotFound("no forecast yet, run the ingest first"))?;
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
