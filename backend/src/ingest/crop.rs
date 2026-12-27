//! Cuts an area out of the world grid.

use super::Result;

/// Values stored row by row: north to south, and west to east inside each row.
#[derive(Debug, PartialEq)]
pub struct Grid {
    pub width: usize,
    pub height: usize,
    pub values: Vec<f32>,
}

/// Limits in degrees, all included. West is negative.
pub struct Area {
    pub west: f64,
    pub east: f64,
    pub south: f64,
    pub north: f64,
}

pub const MEDITERRANEAN: Area = Area {
    west: -10.0,
    east: 40.0,
    south: 28.0,
    north: 48.0,
};

/// Expects a world grid that starts at 90° north, 0° east, with the same step both ways.
pub fn crop(world: &Grid, area: &Area) -> Result<Grid> {
    if world.height != world.width / 2 + 1 || world.values.len() != world.width * world.height {
        return Err("this is not a complete world grid".into());
    }

    let step = 360.0 / world.width as f64;
    let steps = |degrees: f64| (degrees / step).round() as usize;

    let first_row = steps(90.0 - area.north);
    // The grid counts longitude from 0 to 360, so -10 becomes 350.
    let first_column = steps(area.west.rem_euclid(360.0));
    let height = steps(area.north - area.south) + 1;
    let width = steps(area.east - area.west) + 1;

    let mut values = Vec::with_capacity(width * height);
    for row in first_row..first_row + height {
        for i in 0..width {
            // After the last column (359.75°), "%" continues at column 0 (0°).
            let column = (first_column + i) % world.width;
            values.push(world.values[row * world.width + column]);
        }
    }

    Ok(Grid {
        width,
        height,
        values,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A world with one point every 30°: 12 columns and 7 rows.
    /// Each value tells its place: row 2, column 11 holds 211.
    fn small_world() -> Grid {
        let values = (0..7)
            .flat_map(|row| (0..12).map(move |column| (row * 100 + column) as f32))
            .collect();
        Grid {
            width: 12,
            height: 7,
            values,
        }
    }

    #[test]
    fn joins_both_sides_of_zero_degrees() {
        let area = Area {
            west: -60.0,
            east: 30.0,
            south: 0.0,
            north: 30.0,
        };

        let grid = crop(&small_world(), &area).unwrap();

        assert_eq!((grid.width, grid.height), (4, 2));
        // Columns 10 and 11 are 60° and 30° west, then 0 and 1 are 0° and 30° east.
        assert_eq!(
            grid.values,
            [210.0, 211.0, 200.0, 201.0, 310.0, 311.0, 300.0, 301.0]
        );
    }

    #[test]
    fn crops_an_area_that_does_not_cross_zero() {
        let area = Area {
            west: 30.0,
            east: 60.0,
            south: 60.0,
            north: 90.0,
        };

        let grid = crop(&small_world(), &area).unwrap();

        assert_eq!(grid.values, [1.0, 2.0, 101.0, 102.0]);
    }

    #[test]
    fn the_mediterranean_has_the_expected_size() {
        let world = Grid {
            width: 1440,
            height: 721,
            values: vec![0.0; 1440 * 721],
        };

        let grid = crop(&world, &MEDITERRANEAN).unwrap();

        assert_eq!((grid.width, grid.height), (201, 81));
        assert_eq!(grid.values.len(), 201 * 81);
    }

    #[test]
    fn refuses_an_incomplete_world() {
        let mut world = small_world();
        world.values.pop();
        assert!(crop(&world, &MEDITERRANEAN).is_err());
    }
}
