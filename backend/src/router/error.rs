use std::io;

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

/// What an endpoint can answer when it fails, like FastAPI's `HTTPException`.
pub enum ApiError {
    NotFound(&'static str),
    Internal(io::Error),
}

/// Lets `?` turn a file error into an `ApiError`.
impl From<io::Error> for ApiError {
    fn from(error: io::Error) -> Self {
        Self::Internal(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::NotFound(message) => (StatusCode::NOT_FOUND, message),
            Self::Internal(error) => {
                // The details go to our logs, never to the visitor.
                tracing::error!(%error, "request failed");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal error")
            }
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}
