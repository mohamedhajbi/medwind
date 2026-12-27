//! Runs the whole ingest against a fake NOAA that publishes one small run.

mod common;

use std::fs;
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use common::fake_noaa::{U, V, fake_noaa};
use common::{empty_folder, start_server};
use medwind_backend::ingest::pipeline::ingest_run;
use serde_json::{Value, json};

fn read_json(path: PathBuf) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn now() -> DateTime<Utc> {
    "2026-12-27T19:00:00Z".parse().unwrap()
}

#[tokio::test]
async fn a_complete_run_becomes_the_latest() {
    let client = start_server(fake_noaa(&[0, 3])).await;
    let data_dir = empty_folder("complete_run");

    ingest_run(&client, now(), &[0, 3], &data_dir)
        .await
        .unwrap();

    let wind = data_dir.join("wind");
    assert_eq!(
        read_json(wind.join("latest.json")),
        json!({
            "run": "20261227_12",
            "run_time": "2026-12-27T12:00:00Z",
            "forecast_hours": [0, 3]
        })
    );
    let hour_3 = read_json(wind.join("20261227_12/f003.json"));
    assert_eq!(hour_3["valid_time"], "2026-12-27T15:00:00Z");
    assert_eq!((&hour_3["min"], &hour_3["max"]), (&json!(V), &json!(U)));
    assert!(wind.join("20261227_12/f000.png").exists());
    assert!(wind.join("20261227_12/f003.png").exists());
}

#[tokio::test]
async fn a_failed_run_keeps_the_previous_one() {
    // Hour 3 is there, so the run looks complete, but hour 0 is missing.
    let client = start_server(fake_noaa(&[3])).await;
    let data_dir = empty_folder("failed_run");
    let latest = data_dir.join("wind/latest.json");
    fs::create_dir_all(data_dir.join("wind")).unwrap();
    fs::write(&latest, "the previous run").unwrap();

    let error = ingest_run(&client, now(), &[0, 3], &data_dir)
        .await
        .unwrap_err();

    assert!(error.to_string().contains("hour 0 is missing"));
    assert_eq!(fs::read_to_string(&latest).unwrap(), "the previous run");
}
