//! Helpers shared by the test files, like pytest's conftest.py.

// Each test file is its own program, and not all of them use every helper.
#![allow(dead_code)]

pub mod fake_noaa;

use std::fs;
use std::path::{Path, PathBuf};

use axum::Router;
use medwind_backend::ingest::download::NoaaClient;
use tokio::net::TcpListener;

/// Starts a fake NOAA on a free port and returns a client that talks to it.
pub async fn start_server(app: Router) -> NoaaClient {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    NoaaClient::new(&url).unwrap()
}

/// An empty folder inside target/, one per test.
pub fn empty_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    folder
}
