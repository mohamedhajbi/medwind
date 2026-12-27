use std::io::{ErrorKind, Result};
use std::path::{Path, PathBuf};

use crate::data_files;

#[derive(Clone)]
pub struct WindRepository {
    data_dir: PathBuf,
}

impl WindRepository {
    pub fn new(data_dir: PathBuf) -> Self {
        Self { data_dir }
    }

    pub async fn latest_run(&self) -> Result<Option<Vec<u8>>> {
        read(&data_files::latest_run(&self.data_dir)).await
    }

    pub async fn wind_file(
        &self,
        run: &str,
        hour: u32,
        extension: &str,
    ) -> Result<Option<Vec<u8>>> {
        read(&data_files::wind_file(&self.data_dir, run, hour, extension)).await
    }
}

/// A missing file is a normal answer (`None`). Anything else is a real error.
async fn read(path: &Path) -> Result<Option<Vec<u8>>> {
    match tokio::fs::read(path).await {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}
