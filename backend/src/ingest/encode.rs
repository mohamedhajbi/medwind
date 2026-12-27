//! Stores the wind as an image and a description the browser can read.

use chrono::{DateTime, SecondsFormat, TimeDelta, Utc};
use png::{BitDepth, ColorType, Encoder};
use serde::Serialize;

use super::Result;
use super::crop::{Area, Grid};

/// The wind speeds that become colour levels 0 and 255.
#[derive(Debug, Clone, Copy)]
pub struct Range {
    pub min: f32,
    pub max: f32,
}

impl Range {
    /// One range for both fields, so the browser uses the same formula for red and green.
    pub fn of(u: &Grid, v: &Grid) -> Self {
        let values = || u.values.iter().chain(&v.values).copied();
        Self {
            min: values().fold(f32::INFINITY, f32::min),
            max: values().fold(f32::NEG_INFINITY, f32::max),
        }
    }

    fn level(&self, value: f32) -> u8 {
        if self.max <= self.min {
            return 0;
        }
        ((value - self.min) / (self.max - self.min) * 255.0).round() as u8
    }
}

/// Everything the browser needs to turn the image back into wind.
/// Wind = min + colour level / 255 * (max - min)
#[derive(Serialize)]
pub struct Metadata {
    run_time: String,
    valid_time: String,
    forecast_hour: u32,
    width: usize,
    height: usize,
    /// Positions of the outer points, which are the centres of the outer pixels.
    west: f64,
    east: f64,
    south: f64,
    north: f64,
    min: f32,
    max: f32,
    unit: &'static str,
    source: &'static str,
}

impl Metadata {
    pub fn new(
        run: DateTime<Utc>,
        forecast_hour: u32,
        grid: &Grid,
        area: &Area,
        range: Range,
    ) -> Self {
        let valid = run + TimeDelta::hours(forecast_hour.into());
        Self {
            run_time: run.to_rfc3339_opts(SecondsFormat::Secs, true),
            valid_time: valid.to_rfc3339_opts(SecondsFormat::Secs, true),
            forecast_hour,
            width: grid.width,
            height: grid.height,
            west: area.west,
            east: area.east,
            south: area.south,
            north: area.north,
            min: range.min,
            max: range.max,
            unit: "m/s",
            source: "NOAA GFS",
        }
    }
}

/// Writes U in red and V in green. Blue stays at 0.
/// There is no transparency, because browsers can change the colours of transparent pixels.
pub fn to_png(u: &Grid, v: &Grid, range: Range) -> Result<Vec<u8>> {
    if (u.width, u.height) != (v.width, v.height) || u.values.len() != v.values.len() {
        return Err("U and V do not have the same size".into());
    }

    let pixels: Vec<u8> = u
        .values
        .iter()
        .zip(&v.values)
        .flat_map(|(u, v)| [range.level(*u), range.level(*v), 0])
        .collect();

    let mut file = Vec::new();
    let mut encoder = Encoder::new(&mut file, u.width.try_into()?, u.height.try_into()?);
    encoder.set_color(ColorType::Rgb);
    encoder.set_depth(BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&pixels)?;
    writer.finish()?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;
    use crate::ingest::crop::MEDITERRANEAN;

    fn grid(values: &[f32]) -> Grid {
        Grid {
            width: values.len() / 2,
            height: 2,
            values: values.to_vec(),
        }
    }

    fn read_pixels(file: &[u8]) -> Vec<u8> {
        let mut reader = png::Decoder::new(Cursor::new(file)).read_info().unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        reader.next_frame(&mut pixels).unwrap();
        pixels
    }

    #[test]
    fn wind_survives_the_trip_through_the_image() {
        let u = grid(&[-20.0, -3.3, 0.0, 7.7, 12.1, 25.0]);
        let v = grid(&[4.4, -9.9, 0.1, 18.2, -0.6, 1.0]);
        let range = Range::of(&u, &v);
        assert_eq!((range.min, range.max), (-20.0, 25.0));

        let pixels = read_pixels(&to_png(&u, &v, range).unwrap());

        let one_level = (range.max - range.min) / 255.0;
        let wind = |level: u8| range.min + f32::from(level) * one_level;
        for (i, pixel) in pixels.chunks(3).enumerate() {
            // Half a level is the best that rounding can do.
            assert!((wind(pixel[0]) - u.values[i]).abs() <= one_level * 0.501);
            assert!((wind(pixel[1]) - v.values[i]).abs() <= one_level * 0.501);
            assert_eq!(pixel[2], 0);
        }
    }

    #[test]
    fn the_same_wind_everywhere_works() {
        let calm = grid(&[0.0; 4]);
        let range = Range::of(&calm, &calm);

        let pixels = read_pixels(&to_png(&calm, &calm, range).unwrap());

        assert_eq!(pixels, [0; 12]);
    }

    #[test]
    fn refuses_fields_of_different_sizes() {
        let u = grid(&[1.0; 4]);
        let v = grid(&[1.0; 6]);
        assert!(to_png(&u, &v, Range::of(&u, &v)).is_err());
    }

    #[test]
    fn the_valid_time_is_the_run_time_plus_the_forecast_hour() {
        let run = "2026-12-31T18:00:00Z".parse().unwrap();
        let range = Range {
            min: -5.5,
            max: 10.0,
        };

        let metadata = Metadata::new(run, 24, &grid(&[0.0; 4]), &MEDITERRANEAN, range);
        let json = serde_json::to_value(metadata).unwrap();

        assert_eq!(json["run_time"], "2026-12-31T18:00:00Z");
        assert_eq!(json["valid_time"], "2027-01-01T18:00:00Z");
        assert_eq!(json["west"], -10.0);
        assert_eq!(json["min"], -5.5);
    }
}
