//! The wind stored as an image, with a description. Written by the ingest, read by the API.

use std::io::Cursor;

use chrono::{DateTime, SecondsFormat, TimeDelta, Utc};
use png::{BitDepth, ColorType, Decoder, Encoder};
use serde::{Deserialize, Serialize};

use crate::Result;
use crate::ingest::crop::{Area, Grid};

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
#[derive(Serialize, Deserialize)]
pub struct Metadata {
    run_time: String,
    pub valid_time: String,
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
    unit: String,
    source: String,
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
            unit: "m/s".to_string(),
            source: "NOAA GFS".to_string(),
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

/// An image read back from its file.
pub struct WindImage {
    metadata: Metadata,
    pixels: Vec<u8>,
}

impl WindImage {
    pub fn from_png(file: &[u8], metadata: Metadata) -> Result<Self> {
        let mut reader = Decoder::new(Cursor::new(file)).read_info()?;
        let info = reader.info();
        let expected = (metadata.width, metadata.height);
        if (info.width as usize, info.height as usize) != expected
            || (info.color_type, info.bit_depth) != (ColorType::Rgb, BitDepth::Eight)
            || expected.0 < 2
            || expected.1 < 2
        {
            return Err("the image does not match its description".into());
        }

        let mut pixels = vec![0; expected.0 * expected.1 * 3];
        reader.next_frame(&mut pixels)?;
        Ok(Self { metadata, pixels })
    }

    /// Estimates U and V at any place, from the four grid points around it.
    /// Returns `None` outside the map.
    pub fn wind_at(&self, lat: f64, lon: f64) -> Option<(f64, f64)> {
        let m = &self.metadata;
        if !(m.south..=m.north).contains(&lat) || !(m.west..=m.east).contains(&lon) {
            return None;
        }

        // Position in the image: 2.25 means a quarter of the way from column 2 to 3.
        let x = (lon - m.west) / (m.east - m.west) * (m.width - 1) as f64;
        let y = (m.north - lat) / (m.north - m.south) * (m.height - 1) as f64;
        // On the last column or row, use the one before, so there is always a next one.
        let column = (x as usize).min(m.width - 2);
        let row = (y as usize).min(m.height - 2);
        let right = x - column as f64;
        let down = y - row as f64;

        let estimate = |channel| {
            let value = |row, column| self.value(row, column, channel);
            let top = mix(value(row, column), value(row, column + 1), right);
            let bottom = mix(value(row + 1, column), value(row + 1, column + 1), right);
            mix(top, bottom, down)
        };
        Some((estimate(0), estimate(1)))
    }

    /// Channel 0 is U and channel 1 is V.
    fn value(&self, row: usize, column: usize, channel: usize) -> f64 {
        let level = self.pixels[(row * self.metadata.width + column) * 3 + channel];
        let min = f64::from(self.metadata.min);
        let max = f64::from(self.metadata.max);
        min + f64::from(level) / 255.0 * (max - min)
    }
}

/// `share` 0 gives `a`, 1 gives `b`, and 0.5 the middle.
fn mix(a: f64, b: f64, share: f64) -> f64 {
    a + (b - a) * share
}

#[cfg(test)]
mod tests {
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

    /// U is equal to the longitude and V to the latitude, so the right answer is easy to know.
    fn easy_image() -> WindImage {
        let area = Area {
            west: -10.0,
            east: 10.0,
            south: 0.0,
            north: 10.0,
        };
        let u = grid(&[-10.0, 0.0, 10.0, -10.0, 0.0, 10.0]);
        let v = grid(&[10.0, 10.0, 10.0, 0.0, 0.0, 0.0]);
        let range = Range::of(&u, &v);
        let run = "2026-12-27T18:00:00Z".parse().unwrap();
        let metadata = Metadata::new(run, 0, &u, &area, range);
        WindImage::from_png(&to_png(&u, &v, range).unwrap(), metadata).unwrap()
    }

    #[test]
    fn estimates_the_wind_between_and_on_grid_points() {
        let image = easy_image();
        for (lat, lon) in [
            (2.5, 5.0),
            (9.0, -7.0),
            (10.0, -10.0),
            (0.0, 10.0),
            (0.0, 0.0),
        ] {
            let (u, v) = image.wind_at(lat, lon).unwrap();
            // Half a colour level is 0.04 m/s here.
            assert!((u - lon).abs() < 0.05, "U at {lat}, {lon} is {u}");
            assert!((v - lat).abs() < 0.05, "V at {lat}, {lon} is {v}");
        }
    }

    #[test]
    fn there_is_no_wind_outside_the_map() {
        let image = easy_image();
        for (lat, lon) in [(10.1, 0.0), (-0.1, 0.0), (5.0, -10.1), (5.0, 10.1)] {
            assert!(image.wind_at(lat, lon).is_none());
        }
        assert!(image.wind_at(f64::NAN, 0.0).is_none());
        assert!(image.wind_at(5.0, f64::INFINITY).is_none());
    }

    #[test]
    fn refuses_an_image_that_does_not_match_its_description() {
        let mut metadata = easy_image().metadata;
        metadata.width = 4;
        let values = grid(&[0.0; 6]);
        let png = to_png(&values, &values, Range::of(&values, &values)).unwrap();
        assert!(WindImage::from_png(&png, metadata).is_err());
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
