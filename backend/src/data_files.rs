//! Where the wind files are. The ingest writes them and the API reads them.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Content of `latest.json`: the newest run whose files are all ready.
#[derive(Serialize, Deserialize)]
pub struct LatestRun {
    pub run: String,
    pub run_time: String,
    pub forecast_hours: Vec<u32>,
}

pub fn latest_run(data_dir: &Path) -> PathBuf {
    data_dir.join("wind").join("latest.json")
}

/// For example `wind/20261227_18/f024.png`.
pub fn wind_file(data_dir: &Path, run: &str, hour: u32, extension: &str) -> PathBuf {
    data_dir
        .join("wind")
        .join(run)
        .join(format!("f{hour:03}.{extension}"))
}
