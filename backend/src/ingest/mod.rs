//! Downloads wind forecasts from NOAA. Used by the `ingest` command, never by the web server.

pub mod crop;
pub mod decode;
pub mod download;
pub mod encode;
pub mod index;
pub mod pipeline;

use std::error::Error;

/// Any error can be returned with `?`, like letting a Python exception go up.
pub type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;
