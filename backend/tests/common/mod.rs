//! Helpers shared by the test files, like pytest's conftest.py.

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
