//! Runs the whole ingest against a fake NOAA that publishes one small run.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use axum::Router;
use axum::http::header::RANGE;
use axum::http::{HeaderMap, StatusCode, Uri};
use chrono::{DateTime, Utc};
use common::start_server;
use medwind_backend::ingest::pipeline::ingest_run;
use serde_json::{Value, json};

const U: f32 = 3.0;
const V: f32 = -4.0;

/// Builds a GRIB2 message for the GFS grid with the same value everywhere.
/// With 0 bits per point, the message only needs the value itself.
fn grib_message(value: f32) -> Vec<u8> {
    const POINTS: u32 = 1440 * 721;
    const SOUTH: u32 = 0x8000_0000; // GRIB marks negative numbers with the first bit.

    let mut body = Vec::new();
    let mut section = |number: u8, content: &[&[u8]]| {
        let content = content.concat();
        body.extend((content.len() as u32 + 5).to_be_bytes());
        body.push(number);
        body.extend(content);
    };

    // 1: where and when it was made
    section(
        1,
        &[&[0, 7, 0, 0, 2, 1, 1, 0x07, 0xEA, 12, 27, 12, 0, 0, 0, 1]],
    );
    // 3: the grid, every 0.25°, from the north pole to the south pole
    section(
        3,
        &[
            &[0],
            &POINTS.to_be_bytes(),
            &[0; 4],
            &[6],
            &[0; 15],
            &1440_u32.to_be_bytes(),
            &721_u32.to_be_bytes(),
            &[0; 8],
            &90_000_000_u32.to_be_bytes(),
            &[0; 4],
            &[48],
            &(SOUTH + 90_000_000).to_be_bytes(),
            &359_750_000_u32.to_be_bytes(),
            &250_000_u32.to_be_bytes(),
            &250_000_u32.to_be_bytes(),
            &[0],
        ],
    );
    // 4: what was measured, wind at 10 m
    section(
        4,
        &[
            &[0; 4],
            &[2, 2, 2, 0, 96, 0, 0, 0, 1, 0, 0, 0, 0],
            &[103, 0, 0, 0, 0, 10, 255, 0, 0, 0, 0, 0],
        ],
    );
    // 5: how the values are stored
    section(
        5,
        &[
            &POINTS.to_be_bytes(),
            &[0; 2],
            &value.to_be_bytes(),
            &[0; 6],
        ],
    );
    // 6 and 7: no gaps, and no data because every value is the same
    section(6, &[&[255]]);
    section(7, &[]);

    let size = (16 + body.len() + 4) as u64;
    let start = [b"GRIB\0\0\0\x02".as_slice(), &size.to_be_bytes()].concat();
    [start, body, b"7777".to_vec()].concat()
}

/// Publishes these forecast hours of the run of 2026-12-27 at 12:00.
fn fake_noaa(published_hours: &'static [u32]) -> Router {
    Router::new().fallback(move |uri: Uri, headers: HeaderMap| async move {
        let published = published_hours.iter().any(|hour| {
            let file = format!("/gfs.20261227/12/atmos/gfs.t12z.pgrb2.0p25.f{hour:03}");
            uri.path().trim_end_matches(".idx") == file
        });
        if !published {
            return (StatusCode::NOT_FOUND, Vec::new());
        }

        let u = grib_message(U);
        let v = grib_message(V);
        if uri.path().ends_with(".idx") {
            let index = format!(
                "1:0:d=2026122712:UGRD:10 m above ground:\n\
                 2:{}:d=2026122712:VGRD:10 m above ground:\n\
                 3:{}:d=2026122712:TMP:2 m above ground:\n",
                u.len(),
                u.len() + v.len()
            );
            return (StatusCode::OK, index.into_bytes());
        }

        let range = headers[RANGE].to_str().unwrap();
        let (start, end) = range.trim_start_matches("bytes=").split_once('-').unwrap();
        let (start, end): (usize, usize) = (start.parse().unwrap(), end.parse().unwrap());
        let file = [u, v].concat();
        (StatusCode::PARTIAL_CONTENT, file[start..=end].to_vec())
    })
}

/// An empty folder inside target/, one per test.
fn empty_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    folder
}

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
