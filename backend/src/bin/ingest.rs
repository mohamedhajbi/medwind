//! Prepares the Mediterranean wind, from NOAA to files for the map.
//!
//! All forecast hours of the newest run: `cargo run --bin ingest`
//! Only one hour, to try something: `cargo run --bin ingest -- 24`

use std::env;
use std::path::PathBuf;

use chrono::Utc;
use medwind_backend::ingest::Result;
use medwind_backend::ingest::download::{NOAA_URL, NoaaClient};
use medwind_backend::ingest::pipeline::{forecast_hours, ingest_hour, ingest_run};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let only_hour = read_forecast_hour(env::args().nth(1))?;
    let data_dir = PathBuf::from(env::var("DATA_DIR").unwrap_or_else(|_| "data".to_string()));
    let client = NoaaClient::new(NOAA_URL)?;

    match only_hour {
        Some(hour) => ingest_hour(&client, Utc::now(), hour, &data_dir).await,
        None => ingest_run(&client, Utc::now(), &forecast_hours(), &data_dir).await,
    }
}

/// Returns `None` when no hour is given.
fn read_forecast_hour(argument: Option<String>) -> Result<Option<u32>> {
    let Some(text) = argument else {
        return Ok(None);
    };
    match text.parse() {
        Ok(hour) if forecast_hours().contains(&hour) => Ok(Some(hour)),
        _ => Err(format!("the forecast hour must be 0, 3, 6 ... 48, not \"{text}\"").into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_forecast_hour() {
        assert_eq!(read_forecast_hour(None).unwrap(), None);
        for good in [0, 24, 48] {
            assert_eq!(
                read_forecast_hour(Some(good.to_string())).unwrap(),
                Some(good)
            );
        }
        for bad in ["4", "51", "-3", "abc"] {
            assert!(read_forecast_hour(Some(bad.to_string())).is_err());
        }
    }
}
