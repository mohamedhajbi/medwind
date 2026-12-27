use std::io::Result;

use crate::repository::wind::WindRepository;

#[derive(Clone)]
pub struct WindService {
    repository: WindRepository,
}

impl WindService {
    pub fn new(repository: WindRepository) -> Self {
        Self { repository }
    }

    pub async fn latest_run(&self) -> Result<Option<Vec<u8>>> {
        self.repository.latest_run().await
    }

    pub async fn image(&self, run: &str, hour: u32) -> Result<Option<Vec<u8>>> {
        self.wind_file(run, hour, "png").await
    }

    pub async fn metadata(&self, run: &str, hour: u32) -> Result<Option<Vec<u8>>> {
        self.wind_file(run, hour, "json").await
    }

    async fn wind_file(&self, run: &str, hour: u32, extension: &str) -> Result<Option<Vec<u8>>> {
        // The run becomes a folder name, so "../.." must never get through.
        if !is_run_name(run) {
            return Ok(None);
        }
        self.repository.wind_file(run, hour, extension).await
    }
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
