//! Downloads the 10 m wind for one forecast hour and crops it to the Mediterranean:
//! `cargo run --bin ingest -- 24`

use std::path::{Path, PathBuf};
use std::{env, fs};

use chrono::Utc;
use medwind_backend::ingest::Result;
use medwind_backend::ingest::crop::{MEDITERRANEAN, crop};
use medwind_backend::ingest::decode::decode_world;
use medwind_backend::ingest::download::{NOAA_URL, NoaaClient};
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

    let folder = PathBuf::from(data_dir)
        .join("raw")
        .join(forecast.run.format("%Y%m%d_%H").to_string());
    fs::create_dir_all(&folder)?;
    save(&folder.join(format!("f{forecast_hour:03}_u.grib2")), &u)?;
    save(&folder.join(format!("f{forecast_hour:03}_v.grib2")), &v)?;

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
