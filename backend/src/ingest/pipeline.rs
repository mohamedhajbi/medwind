//! The whole job, from NOAA to files for the map.

use std::fs;
use std::path::Path;

use chrono::{DateTime, SecondsFormat, Utc};
use serde::Serialize;

use super::Result;
use super::crop::{MEDITERRANEAN, crop};
use super::decode::decode_world;
use super::download::{Forecast, NoaaClient};
use super::encode::{Metadata, Range, to_png};
use super::index::find_wind_field;

const LAST_HOUR: u32 = 48;
const HOURS_BETWEEN_FORECASTS: usize = 3;

/// Content of `latest.json`: the newest run whose files are all ready.
#[derive(Serialize)]
struct LatestRun<'a> {
    run: String,
    run_time: String,
    forecast_hours: &'a [u32],
}

/// 0, 3, 6 ... 48
pub fn forecast_hours() -> Vec<u32> {
    (0..=LAST_HOUR).step_by(HOURS_BETWEEN_FORECASTS).collect()
}

/// Prepares every hour of the newest complete run, then makes it the latest run.
/// If anything fails, `latest.json` still points to the previous run.
pub async fn ingest_run(
    client: &NoaaClient,
    now: DateTime<Utc>,
    hours: &[u32],
    data_dir: &Path,
) -> Result<()> {
    // NOAA publishes the hours in order, so the last one tells us the run is complete.
    let last_hour = *hours.last().ok_or("no forecast hours given")?;
    let run = client.find_latest(now, last_hour).await?.run;
    tracing::info!(%run, hours = hours.len(), "run found");

    for &hour in hours {
        let forecast = client
            .fetch_forecast(run, hour)
            .await?
            .ok_or_else(|| format!("forecast hour {hour} is missing from run {run}"))?;
        prepare_hour(client, &forecast, data_dir).await?;
    }

    let latest = LatestRun {
        run: run_name(run),
        run_time: run.to_rfc3339_opts(SecondsFormat::Secs, true),
        forecast_hours: hours,
    };
    let path = data_dir.join("wind").join("latest.json");
    save(&path, &serde_json::to_vec_pretty(&latest)?)?;
    tracing::info!(run = latest.run, "run complete, now the latest");
    Ok(())
}

/// Prepares one hour of the newest run that has it. Does not change `latest.json`.
pub async fn ingest_hour(
    client: &NoaaClient,
    now: DateTime<Utc>,
    hour: u32,
    data_dir: &Path,
) -> Result<()> {
    let forecast = client.find_latest(now, hour).await?;
    prepare_hour(client, &forecast, data_dir).await
}

async fn prepare_hour(client: &NoaaClient, forecast: &Forecast, data_dir: &Path) -> Result<()> {
    let u_range = find_wind_field(&forecast.index, "UGRD")?;
    let v_range = find_wind_field(&forecast.index, "VGRD")?;
    let u = client.fetch_field(&forecast.path, &u_range).await?;
    let v = client.fetch_field(&forecast.path, &v_range).await?;

    let u = crop(&decode_world(&u)?, &MEDITERRANEAN)?;
    let v = crop(&decode_world(&v)?, &MEDITERRANEAN)?;

    let range = Range::of(&u, &v);
    let image = to_png(&u, &v, range)?;
    let metadata = Metadata::new(forecast.run, forecast.hour, &u, &MEDITERRANEAN, range);

    // The JSON is saved last, so when it exists, the image is ready too.
    let folder = data_dir.join("wind").join(run_name(forecast.run));
    let name = format!("f{:03}", forecast.hour);
    save(&folder.join(format!("{name}.png")), &image)?;
    save(
        &folder.join(format!("{name}.json")),
        &serde_json::to_vec_pretty(&metadata)?,
    )?;
    tracing::info!(hour = forecast.hour, folder = %folder.display(), "saved");
    Ok(())
}

/// For example `20261227_18`.
fn run_name(run: DateTime<Utc>) -> String {
    run.format("%Y%m%d_%H").to_string()
}

/// Writes to a temporary name first, so a stopped write never looks like a finished file.
fn save(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let temporary = path.with_extension("part");
    fs::write(&temporary, bytes)?;
    fs::rename(&temporary, path)?;
    Ok(())
}
