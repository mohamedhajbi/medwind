//! Talks to NOAA's public bucket.

use std::time::Duration;

use chrono::{DateTime, DurationRound, TimeDelta, Utc};
use reqwest::header::RANGE;
use reqwest::{Client, StatusCode};

use super::Result;
use super::index::ByteRange;

pub const NOAA_URL: &str = "https://noaa-gfs-bdp-pds.s3.amazonaws.com";

const HOURS_BETWEEN_RUNS: i64 = 6;
const RUNS_TO_TRY: i64 = 8;

/// A forecast file that exists on the server, with its index.
#[derive(Debug)]
pub struct Forecast {
    pub run: DateTime<Utc>,
    pub hour: u32,
    pub path: String,
    pub index: String,
}

pub struct NoaaClient {
    http: Client,
    base_url: String,
}

impl NoaaClient {
    /// The URL is a parameter so the tests can use a local server.
    pub fn new(base_url: &str) -> Result<Self> {
        let http = Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(60))
            .build()?;
        Ok(Self {
            http,
            base_url: base_url.to_string(),
        })
    }

    /// Finds the newest run that has this forecast hour, going back two days at most.
    pub async fn find_latest(&self, now: DateTime<Utc>, hour: u32) -> Result<Forecast> {
        for run in recent_runs(now)? {
            if let Some(forecast) = self.fetch_forecast(run, hour).await? {
                return Ok(forecast);
            }
            tracing::info!(%run, "run not available yet, trying the one before");
        }
        Err("no GFS run found in the last two days".into())
    }

    /// Returns `None` if the file is not published yet.
    pub async fn fetch_forecast(&self, run: DateTime<Utc>, hour: u32) -> Result<Option<Forecast>> {
        let path = file_path(run, hour);
        let url = format!("{}/{path}.idx", self.base_url);
        let response = self.http.get(url).send().await?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let index = response.error_for_status()?.text().await?;
        Ok(Some(Forecast {
            run,
            hour,
            path,
            index,
        }))
    }

    /// Downloads one field and checks that it is a complete GRIB message.
    pub async fn fetch_field(&self, path: &str, range: &ByteRange) -> Result<Vec<u8>> {
        let response = self
            .http
            .get(format!("{}/{path}", self.base_url))
            .header(RANGE, format!("bytes={}-{}", range.start, range.end))
            .send()
            .await?
            .error_for_status()?;

        // Any other success status could mean the whole 500 MB file is coming.
        if response.status() != StatusCode::PARTIAL_CONTENT {
            return Err(format!("expected part of the file, got {}", response.status()).into());
        }

        let bytes = response.bytes().await?.to_vec();
        if bytes.len() as u64 != range.size() {
            return Err(format!("expected {} bytes, got {}", range.size(), bytes.len()).into());
        }
        if !bytes.starts_with(b"GRIB") || !bytes.ends_with(b"7777") {
            return Err("the downloaded bytes are not one complete GRIB message".into());
        }
        Ok(bytes)
    }
}

/// GFS runs start at 00, 06, 12 and 18 UTC. Newest first.
fn recent_runs(now: DateTime<Utc>) -> Result<Vec<DateTime<Utc>>> {
    let newest = now.duration_trunc(TimeDelta::hours(HOURS_BETWEEN_RUNS))?;
    let runs = (0..RUNS_TO_TRY)
        .map(|i| newest - TimeDelta::hours(i * HOURS_BETWEEN_RUNS))
        .collect();
    Ok(runs)
}

fn file_path(run: DateTime<Utc>, forecast_hour: u32) -> String {
    let date = run.format("%Y%m%d");
    let hour = run.format("%H");
    format!("gfs.{date}/{hour}/atmos/gfs.t{hour}z.pgrb2.0p25.f{forecast_hour:03}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn time(text: &str) -> DateTime<Utc> {
        text.parse().unwrap()
    }

    #[test]
    fn recent_runs_go_back_past_midnight() {
        let runs = recent_runs(time("2027-01-01T07:45:00Z")).unwrap();

        assert_eq!(runs.len(), 8);
        assert_eq!(runs[0], time("2027-01-01T06:00:00Z"));
        assert_eq!(runs[1], time("2027-01-01T00:00:00Z"));
        assert_eq!(runs[2], time("2026-12-31T18:00:00Z"));
    }

    #[test]
    fn file_path_matches_the_noaa_layout() {
        assert_eq!(
            file_path(time("2026-12-27T06:00:00Z"), 3),
            "gfs.20261227/06/atmos/gfs.t06z.pgrb2.0p25.f003"
        );
    }
}
