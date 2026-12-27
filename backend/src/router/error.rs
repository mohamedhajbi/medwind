use std::io;

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

use crate::AnyError;
use crate::service::wind::PointError;

pub const NO_FORECAST: &str = "no forecast yet, run the ingest first";

/// What an endpoint can answer when it fails, like FastAPI's `HTTPException`.
pub enum ApiError {
    BadRequest(String),
    NotFound(&'static str),
    Internal(AnyError),
}

/// Lets `?` turn a file error into an `ApiError`.
impl From<io::Error> for ApiError {
    fn from(error: io::Error) -> Self {
        Self::Internal(error.into())
    }
}

impl From<PointError> for ApiError {
    fn from(error: PointError) -> Self {
        match error {
            PointError::NoForecast => Self::NotFound(NO_FORECAST),
            PointError::UnknownHour => {
                Self::BadRequest("this forecast hour does not exist, see /runs/latest".to_string())
            }
            PointError::OutsideMap => Self::BadRequest("this place is outside the map".to_string()),
            PointError::Broken(error) => Self::Internal(error),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::BadRequest(message) => (StatusCode::BAD_REQUEST, message),
            Self::NotFound(message) => (StatusCode::NOT_FOUND, message.to_string()),
            Self::Internal(error) => {
                // The details go to our logs, never to the visitor.
                tracing::error!(%error, "request failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal error".to_string(),
                )
            }
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}
