//! Downloads wind forecasts from NOAA. Used by the `ingest` command, never by the web server.

pub mod crop;
pub mod decode;
pub mod download;
pub mod index;
pub mod pipeline;

pub use crate::Result;
