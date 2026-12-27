//! Starts logging and the web server.

use std::env;
use std::error::Error;
use std::path::PathBuf;

use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt::init();

    let address = env::var("BIND_ADDRESS").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
    let data_dir = PathBuf::from(env::var("DATA_DIR").unwrap_or_else(|_| "data".to_string()));
    let listener = TcpListener::bind(&address).await?;
    tracing::info!(%address, data_dir = %data_dir.display(), "server started");

    axum::serve(listener, medwind_backend::create_app(data_dir)).await?;
    Ok(())
}
