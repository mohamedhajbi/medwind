use std::io;

use serde::Serialize;

use crate::data_files::LatestRun;
use crate::repository::wind::WindRepository;
use crate::wind_image::{Metadata, WindImage};
use crate::{AnyError, Result};

/// The wind at one place.
#[derive(Serialize)]
pub struct WindPoint {
    run: String,
    hour: u32,
    valid_time: String,
    lat: f64,
    lon: f64,
    u: f64,
    v: f64,
    speed: f64,
    /// Where the wind comes from, in degrees: 0 is north, 90 is east. `None` when it is calm.
    direction: Option<u32>,
    unit: &'static str,
}

/// Why there is no wind to return.
pub enum PointError {
    NoForecast,
    UnknownHour,
    OutsideMap,
    Broken(AnyError),
}

/// Lets `?` turn any other error into `Broken`.
impl From<AnyError> for PointError {
    fn from(error: AnyError) -> Self {
        Self::Broken(error)
    }
}

#[derive(Clone)]
pub struct WindService {
    repository: WindRepository,
}

impl WindService {
    pub fn new(repository: WindRepository) -> Self {
        Self { repository }
    }

    pub async fn latest_run(&self) -> io::Result<Option<Vec<u8>>> {
        self.repository.latest_run().await
    }

    pub async fn image(&self, run: &str, hour: u32) -> io::Result<Option<Vec<u8>>> {
        self.wind_file(run, hour, "png").await
    }

    pub async fn metadata(&self, run: &str, hour: u32) -> io::Result<Option<Vec<u8>>> {
        self.wind_file(run, hour, "json").await
    }

    /// Estimates the wind at one place, from the latest run.
    pub async fn point(
        &self,
        lat: f64,
        lon: f64,
        hour: u32,
    ) -> std::result::Result<WindPoint, PointError> {
        let latest = self.read_latest().await?.ok_or(PointError::NoForecast)?;
        if !latest.forecast_hours.contains(&hour) {
            return Err(PointError::UnknownHour);
        }
        let (image, valid_time) = self.read_image(&latest.run, hour).await?;
        let (u, v) = image.wind_at(lat, lon).ok_or(PointError::OutsideMap)?;

        let speed = one_decimal(u.hypot(v));
        Ok(WindPoint {
            run: latest.run,
            hour,
            valid_time,
            lat,
            lon,
            u: one_decimal(u),
            v: one_decimal(v),
            speed,
            direction: (speed > 0.0).then(|| direction_from(u, v)),
            unit: "m/s",
        })
    }

    async fn read_latest(&self) -> Result<Option<LatestRun>> {
        match self.latest_run().await? {
            Some(json) => Ok(Some(serde_json::from_slice(&json)?)),
            None => Ok(None),
        }
    }

    /// Returns the image and the time its forecast is for.
    async fn read_image(&self, run: &str, hour: u32) -> Result<(WindImage, String)> {
        let missing = || format!("hour {hour} of run {run} is missing");
        let png = self.image(run, hour).await?.ok_or_else(missing)?;
        let json = self.metadata(run, hour).await?.ok_or_else(missing)?;

        let metadata: Metadata = serde_json::from_slice(&json)?;
        let valid_time = metadata.valid_time.clone();
        Ok((WindImage::from_png(&png, metadata)?, valid_time))
    }

    async fn wind_file(
        &self,
        run: &str,
        hour: u32,
        extension: &str,
    ) -> io::Result<Option<Vec<u8>>> {
        // The run becomes a folder name, so "../.." must never get through.
        if !is_run_name(run) {
            return Ok(None);
        }
        self.repository.wind_file(run, hour, extension).await
    }
}

/// The image is precise to about 0.1 m/s, so more decimals would be false precision.
fn one_decimal(value: f64) -> f64 {
    // Adding 0 turns "-0.0" into "0.0".
    (value * 10.0).round() / 10.0 + 0.0
}

/// U and V say where the air goes. Weather reports say where it comes from, the opposite.
fn direction_from(u: f64, v: f64) -> u32 {
    let degrees = (-u).atan2(-v).to_degrees().rem_euclid(360.0);
    // 359.7 rounds to 360, which is north again.
    degrees.round() as u32 % 360
}

/// Accepts only 8 digits, "_" and 2 digits, like `20261227_18`.
fn is_run_name(text: &str) -> bool {
    text.len() == 11
        && text.char_indices().all(|(i, character)| match i {
            8 => character == '_',
            _ => character.is_ascii_digit(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direction_is_where_the_wind_comes_from() {
        assert_eq!(direction_from(0.0, -5.0), 0); // blows to the south: a north wind
        assert_eq!(direction_from(-5.0, 0.0), 90);
        assert_eq!(direction_from(0.0, 5.0), 180);
        assert_eq!(direction_from(5.0, 0.0), 270);
        assert_eq!(direction_from(5.0, -5.0), 315); // the Mistral, from the north-west
        assert_eq!(direction_from(0.01, -5.0), 0); // 359.9 is north, not 360
    }

    #[test]
    fn rounds_without_a_minus_zero() {
        assert_eq!(one_decimal(-3.26), -3.3);
        assert_eq!(one_decimal(-0.04).to_string(), "0");
    }

    #[test]
    fn accepts_only_run_names() {
        assert!(is_run_name("20261227_18"));
        for bad in [
            "",
            "..",
            "../../.env",
            "20261227-18",
            "20261227_1",
            "20261227_18/",
            "2026122_718",
            "é0261227_1",
        ] {
            assert!(!is_run_name(bad), "{bad} should be refused");
        }
    }
}
