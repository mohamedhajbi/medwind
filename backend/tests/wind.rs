//! Tests the wind endpoints with small made-up files.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use axum::body::{Body, to_bytes};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::{Request, StatusCode};
use common::empty_folder;
use tower::ServiceExt;

struct Answer {
    status: StatusCode,
    content_type: String,
    cache: Option<String>,
    body: String,
}

async fn get(data_dir: &Path, uri: &str) -> Answer {
    let request = Request::builder().uri(uri).body(Body::empty()).unwrap();
    let response = medwind_backend::create_app(data_dir.to_path_buf())
        .oneshot(request)
        .await
        .unwrap();

    let header = |name| {
        let value = response.headers().get(name)?;
        Some(value.to_str().unwrap().to_string())
    };
    let content_type = header(CONTENT_TYPE).unwrap_or_default();
    let cache = header(CACHE_CONTROL);
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1024).await.unwrap();
    Answer {
        status,
        content_type,
        cache,
        body: String::from_utf8(bytes.to_vec()).unwrap(),
    }
}

/// A data folder with one run and one forecast hour, and a secret next to it.
fn data_with_one_hour(name: &str) -> PathBuf {
    let folder = empty_folder(name);
    let data_dir = folder.join("data");
    let run = data_dir.join("wind/20261227_18");
    fs::create_dir_all(&run).unwrap();
    fs::write(data_dir.join("wind/latest.json"), "the latest run").unwrap();
    fs::write(run.join("f024.png"), "the image").unwrap();
    fs::write(run.join("f024.json"), "the metadata").unwrap();
    fs::write(folder.join("f024.json"), "secret").unwrap();
    data_dir
}

#[tokio::test]
async fn serves_the_latest_run() {
    let answer = get(&data_with_one_hour("latest_run"), "/runs/latest").await;

    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.content_type, "application/json");
    assert_eq!(answer.cache.as_deref(), Some("no-cache"));
    assert_eq!(answer.body, "the latest run");
}

#[tokio::test]
async fn serves_the_image_and_its_metadata() {
    let data_dir = data_with_one_hour("image_and_metadata");

    let image = get(&data_dir, "/wind/20261227_18/24.png").await;
    assert_eq!(image.status, StatusCode::OK);
    assert_eq!(image.content_type, "image/png");
    assert_eq!(image.cache.as_deref(), Some("public, max-age=3600"));
    assert_eq!(image.body, "the image");

    let metadata = get(&data_dir, "/wind/20261227_18/24.json").await;
    assert_eq!(metadata.status, StatusCode::OK);
    assert_eq!(metadata.content_type, "application/json");
    assert_eq!(metadata.body, "the metadata");
}

#[tokio::test]
async fn no_data_yet_is_a_clear_404() {
    let answer = get(&empty_folder("no_data"), "/runs/latest").await;

    assert_eq!(answer.status, StatusCode::NOT_FOUND);
    assert!(answer.body.contains("run the ingest first"));
}

#[tokio::test]
async fn unknown_or_unsafe_files_are_404() {
    let data_dir = data_with_one_hour("unsafe_files");

    for uri in [
        "/wind/20261227_18/3.png",
        "/wind/20261226_18/24.png",
        "/wind/20261227_18/24.txt",
        "/wind/20261227_18/24",
        "/wind/20261227_18/abc.png",
        "/wind/20261227_18/-3.png",
        // "%2F" is "/", so this one asks for "../../f024.json", the secret.
        "/wind/..%2F../24.json",
        "/wind/..%5C../24.json",
        "/wind/20261227_18/..%2F..%2F..%2Ff024.json",
    ] {
        let answer = get(&data_dir, uri).await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND, "{uri}");
        assert!(!answer.body.contains("secret"), "{uri}");
    }
}

#[tokio::test]
async fn a_file_error_does_not_show_its_details() {
    let data_dir = empty_folder("file_error");
    // A folder where a file should be cannot be read.
    fs::create_dir_all(data_dir.join("wind/latest.json")).unwrap();

    let answer = get(&data_dir, "/runs/latest").await;

    assert_eq!(answer.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(answer.body, r#"{"error":"internal error"}"#);
}
