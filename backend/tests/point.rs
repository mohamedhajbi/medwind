//! Prepares a run from the fake NOAA, then asks the API for the wind at one place.

mod common;

use std::path::{Path, PathBuf};

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use common::fake_noaa::fake_noaa;
use common::{empty_folder, start_server};
use medwind_backend::ingest::pipeline::ingest_run;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn data_with_one_run(name: &str) -> PathBuf {
    let client = start_server(fake_noaa(&[0, 3])).await;
    let data_dir = empty_folder(name);
    let now = "2026-12-27T19:00:00Z".parse().unwrap();
    ingest_run(&client, now, &[0, 3], &data_dir).await.unwrap();
    data_dir
}

async fn get(data_dir: &Path, query: &str) -> (StatusCode, Value) {
    let request = Request::builder()
        .uri(format!("/wind/point{query}"))
        .body(Body::empty())
        .unwrap();
    let response = medwind_backend::create_app(data_dir.to_path_buf())
        .oneshot(request)
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1024).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

#[tokio::test]
async fn returns_the_wind_at_one_place() {
    let data_dir = data_with_one_run("point").await;

    let (status, wind) = get(&data_dir, "?lat=36.8&lon=10.2&hour=3").await;

    assert_eq!(status, StatusCode::OK);
    // U is 3 and V is -4 everywhere, so the speed is 5 and the wind comes from the north-west.
    assert_eq!(
        wind,
        json!({
            "run": "20261227_12",
            "hour": 3,
            "valid_time": "2026-12-27T15:00:00Z",
            "lat": 36.8,
            "lon": 10.2,
            "u": 3.0,
            "v": -4.0,
            "speed": 5.0,
            "direction": 323,
            "unit": "m/s"
        })
    );
}

#[tokio::test]
async fn bad_requests_get_a_clear_400() {
    let data_dir = data_with_one_run("bad_point").await;

    for (query, message) in [
        ("?lat=51.5&lon=0&hour=3", "outside the map"),
        ("?lat=NaN&lon=0&hour=3", "outside the map"),
        ("?lat=36.8&lon=10.2&hour=4", "forecast hour does not exist"),
        ("?lat=36.8&lon=10.2", "hour"),
        ("?lat=abc&lon=10.2&hour=3", "lat"),
        ("", "lat"),
    ] {
        let (status, answer) = get(&data_dir, query).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{query}");
        let error = answer["error"].as_str().unwrap();
        assert!(error.contains(message), "{query} answered: {error}");
    }
}

#[tokio::test]
async fn no_data_yet_is_a_404() {
    let (status, _) = get(&empty_folder("no_point"), "?lat=36.8&lon=10.2&hour=3").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
