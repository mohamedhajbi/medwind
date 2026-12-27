//! Turns the bytes of one GRIB2 message into a grid of numbers.

use grib::{Grib2SubmessageDecoder, LatLons};

use super::Result;
use super::crop::Grid;

const WIDTH: usize = 1440;
const HEIGHT: usize = 721;

/// Latitude and longitude, in degrees.
type Point = (f64, f64);

/// Decodes one GFS field that covers the whole world, in m/s for the wind.
pub fn decode_world(bytes: &[u8]) -> Result<Grid> {
    let file = grib::from_bytes(bytes)?;
    let (_, message) = file.iter().next().ok_or("the file has no GRIB message")?;

    let shape = message.grid_shape()?;
    let mut points = message.latlons()?;
    check_grid(shape, [points.next(), points.next(), points.last()])?;

    let values: Vec<f32> = Grib2SubmessageDecoder::from(message)?.dispatch()?.collect();
    if values.len() != WIDTH * HEIGHT {
        return Err(format!("expected {} values, got {}", WIDTH * HEIGHT, values.len()).into());
    }
    if values.iter().any(|value| !value.is_finite()) {
        return Err("some values are missing".into());
    }

    Ok(Grid {
        width: WIDTH,
        height: HEIGHT,
        values,
    })
}

/// Checks the size, and that points go west to east from the north pole to the south pole.
/// If NOAA changes this, we want an error here, not a map with wrong wind.
fn check_grid(shape: (usize, usize), first_second_last: [Option<Point>; 3]) -> Result<()> {
    if shape != (WIDTH, HEIGHT) {
        return Err(format!("expected a {WIDTH} x {HEIGHT} grid, got {shape:?}").into());
    }

    let expected = [(90.0, 0.0), (90.0, 0.25), (-90.0, 359.75)];
    for (point, (latitude, longitude)) in first_second_last.into_iter().zip(expected) {
        let (lat, lon) = point.ok_or("the grid has no points")?;
        // 359.75 and -0.25 are the same longitude, so measure the distance around the circle.
        let lon_difference = (lon - longitude + 180.0).rem_euclid(360.0) - 180.0;
        if (lat - latitude).abs() > 0.001 || lon_difference.abs() > 0.001 {
            return Err(
                format!("expected a point at {latitude}, {longitude}, got {lat}, {lon}").into(),
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const GFS_POINTS: [Option<Point>; 3] =
        [Some((90.0, 0.0)), Some((90.0, 0.25)), Some((-90.0, 359.75))];

    #[test]
    fn accepts_the_gfs_grid() {
        assert!(check_grid((1440, 721), GFS_POINTS).is_ok());
    }

    #[test]
    fn accepts_the_last_longitude_written_as_negative() {
        let points = [Some((90.0, 0.0)), Some((90.0, 0.25)), Some((-90.0, -0.25))];
        assert!(check_grid((1440, 721), points).is_ok());
    }

    #[test]
    fn refuses_a_grid_that_goes_east_to_west() {
        let points = [Some((90.0, 0.0)), Some((90.0, -0.25)), Some((-90.0, 0.25))];
        assert!(check_grid((1440, 721), points).is_err());
    }

    #[test]
    fn refuses_another_size() {
        assert!(check_grid((720, 361), GFS_POINTS).is_err());
    }

    #[test]
    fn refuses_a_grid_that_starts_in_the_south() {
        let flipped = [
            Some((-90.0, 0.0)),
            Some((-90.0, 0.25)),
            Some((90.0, 359.75)),
        ];
        assert!(check_grid((1440, 721), flipped).is_err());
    }

    #[test]
    fn damaged_bytes_are_an_error() {
        assert!(decode_world(b"").is_err());
        assert!(decode_world(b"GRIBdata7777").is_err());
    }
}
