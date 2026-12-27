//! Tests the download code against a small local server, never against NOAA.

use axum::Router;
use axum::http::StatusCode;
use axum::routing::get;
use chrono::{DateTime, Utc};
use medwind_backend::ingest::download::NoaaClient;
use medwind_backend::ingest::index::ByteRange;
use tokio::net::TcpListener;

async fn start_server(app: Router) -> NoaaClient {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    NoaaClient::new(&url).unwrap()
}

/// Asks for 12 bytes from a server that always gives this answer.
async fn fetch_12_bytes(status: StatusCode, body: &'static str) -> Result<Vec<u8>, String> {
    let client =
        start_server(Router::new().route("/file", get(move || async move { (status, body) })))
            .await;
    let range = ByteRange { start: 0, end: 11 };
    client
        .fetch_field("file", &range)
        .await
        .map_err(|error| error.to_string())
}

#[tokio::test]
async fn uses_the_previous_run_when_the_newest_is_missing() {
    let app = Router::new().route(
        "/gfs.20261227/12/atmos/gfs.t12z.pgrb2.0p25.f024.idx",
        get(|| async { "the index" }),
    );
    let client = start_server(app).await;
    let now: DateTime<Utc> = "2026-12-27T19:00:00Z".parse().unwrap();

    let forecast = client.find_latest(now, 24).await.unwrap();

    assert_eq!(forecast.run.to_rfc3339(), "2026-12-27T12:00:00+00:00");
    assert_eq!(forecast.index, "the index");
}

#[tokio::test]
async fn a_server_error_is_not_treated_as_a_missing_run() {
    let app = Router::new().fallback(|| async { StatusCode::INTERNAL_SERVER_ERROR });
    let client = start_server(app).await;

    let error = client.find_latest(Utc::now(), 0).await.unwrap_err();

    assert!(error.to_string().contains("500"));
}

#[tokio::test]
async fn accepts_a_complete_message() {
    let bytes = fetch_12_bytes(StatusCode::PARTIAL_CONTENT, "GRIBdata7777").await;
    assert_eq!(bytes.unwrap(), b"GRIBdata7777");
}

#[tokio::test]
async fn refuses_a_server_that_sends_the_whole_file() {
    let error = fetch_12_bytes(StatusCode::OK, "GRIBdata7777").await;
    assert!(error.unwrap_err().contains("expected part of the file"));
}

#[tokio::test]
async fn refuses_a_short_or_damaged_message() {
    let short = fetch_12_bytes(StatusCode::PARTIAL_CONTENT, "GRIB7777").await;
    assert!(short.unwrap_err().contains("expected 12 bytes"));

    let damaged = fetch_12_bytes(StatusCode::PARTIAL_CONTENT, "GRIBdata0000").await;
    assert!(damaged.unwrap_err().contains("not one complete GRIB"));
}
