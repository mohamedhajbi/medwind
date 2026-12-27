//! Prepares the Mediterranean wind for one forecast hour, from NOAA to files for the map:
//! `cargo run --bin ingest -- 24`

use std::path::{Path, PathBuf};
use std::{env, fs};

use chrono::Utc;
use medwind_backend::ingest::Result;
use medwind_backend::ingest::crop::{MEDITERRANEAN, crop};
use medwind_backend::ingest::decode::decode_world;
use medwind_backend::ingest::download::{NOAA_URL, NoaaClient};
use medwind_backend::ingest::encode::{Metadata, Range, to_png};
use medwind_backend::ingest::index::find_wind_field;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let forecast_hour = read_forecast_hour(env::args().nth(1))?;
    let data_dir = env::var("DATA_DIR").unwrap_or_else(|_| "data".to_string());

    let client = NoaaClient::new(NOAA_URL)?;
    let forecast = client.find_latest(Utc::now(), forecast_hour).await?;
    tracing::info!(run = %forecast.run, forecast_hour, "forecast found");

    // Download both fields before saving, so we never keep only one of them.
    let u_range = find_wind_field(&forecast.index, "UGRD")?;
    let v_range = find_wind_field(&forecast.index, "VGRD")?;
    let u = client.fetch_field(&forecast.path, &u_range).await?;
    let v = client.fetch_field(&forecast.path, &v_range).await?;

    let data_dir = PathBuf::from(data_dir);
    let run_name = forecast.run.format("%Y%m%d_%H").to_string();
    let raw_folder = data_dir.join("raw").join(&run_name);
    save(&raw_folder.join(format!("f{forecast_hour:03}_u.grib2")), &u)?;
    save(&raw_folder.join(format!("f{forecast_hour:03}_v.grib2")), &v)?;

    let u = crop(&decode_world(&u)?, &MEDITERRANEAN)?;
    let v = crop(&decode_world(&v)?, &MEDITERRANEAN)?;
    let strongest = u
        .values
        .iter()
        .zip(&v.values)
        .map(|(u, v)| u.hypot(*v))
        .fold(0.0, f32::max);
    tracing::info!(
        width = u.width,
        height = u.height,
        strongest_wind = strongest,
        "cropped to the Mediterranean, speeds in m/s"
    );

    let range = Range::of(&u, &v);
    let image = to_png(&u, &v, range)?;
    let metadata = Metadata::new(forecast.run, forecast_hour, &u, &MEDITERRANEAN, range);
    let metadata = serde_json::to_vec_pretty(&metadata)?;

    // The JSON is saved last, so when it exists, the image is ready too.
    let wind_folder = data_dir.join("wind").join(&run_name);
    save(
        &wind_folder.join(format!("f{forecast_hour:03}.png")),
        &image,
    )?;
    save(
        &wind_folder.join(format!("f{forecast_hour:03}.json")),
        &metadata,
    )?;
    Ok(())
}

/// Accepts 0 to 48, every 3 hours. Uses 0 when no hour is given.
fn read_forecast_hour(argument: Option<String>) -> Result<u32> {
    let Some(text) = argument else {
        return Ok(0);
    };
    match text.parse::<u32>() {
        Ok(hour) if hour <= 48 && hour % 3 == 0 => Ok(hour),
        _ => Err(format!("the forecast hour must be 0, 3, 6 ... 48, not \"{text}\"").into()),
    }
}

/// Writes to a temporary name first, so a stopped write never looks like a finished file.
fn save(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let temporary = path.with_extension("part");
    fs::write(&temporary, bytes)?;
    fs::rename(&temporary, path)?;
    tracing::info!(path = %path.display(), bytes = bytes.len(), "saved");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_forecast_hour() {
        assert_eq!(read_forecast_hour(None).unwrap(), 0);
        assert_eq!(read_forecast_hour(Some("24".to_string())).unwrap(), 24);
        for bad in ["4", "51", "-3", "abc"] {
            assert!(read_forecast_hour(Some(bad.to_string())).is_err());
        }
    }
}
