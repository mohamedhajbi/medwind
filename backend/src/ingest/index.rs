//! Reads a GFS `.idx` file, the table of contents of a GRIB2 file.
//!
//! Each line describes one field and the byte where it starts:
//! `588:421945223:d=2026122712:UGRD:10 m above ground:24 hour fcst:`

use super::Result;

/// The first and last byte of a field, both included.
#[derive(Debug, PartialEq)]
pub struct ByteRange {
    pub start: u64,
    pub end: u64,
}

impl ByteRange {
    pub fn size(&self) -> u64 {
        self.end - self.start + 1
    }
}

/// Finds the bytes of a 10 m wind field: "UGRD" (west to east) or "VGRD" (south to north).
pub fn find_wind_field(index: &str, name: &str) -> Result<ByteRange> {
    let mut lines = index.lines();
    let wanted = format!(":{name}:10 m above ground:");

    let line = lines
        .find(|line| line.contains(&wanted))
        .ok_or_else(|| format!("{name} at 10 m is not in the index"))?;
    // A field ends just before the next one starts.
    let next_line = lines
        .next()
        .ok_or_else(|| format!("no field after {name}, so its end is unknown"))?;

    let start = start_byte(line)?;
    let next_start = start_byte(next_line)?;
    if next_start <= start {
        return Err(format!("the index gives {name} no bytes of its own").into());
    }

    Ok(ByteRange {
        start,
        end: next_start - 1,
    })
}

fn start_byte(line: &str) -> Result<u64> {
    let text = line
        .split(':')
        .nth(1)
        .ok_or_else(|| format!("bad index line: {line}"))?;
    Ok(text.parse()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INDEX: &str = "\
587:421000000:d=2026122712:UGRD:20 m above ground:24 hour fcst:
588:421945223:d=2026122712:UGRD:10 m above ground:24 hour fcst:
589:422905872:d=2026122712:VGRD:10 m above ground:24 hour fcst:
590:423844623:d=2026122712:TMP:2 m above ground:24 hour fcst:
";

    #[test]
    fn finds_both_wind_fields() {
        let u = find_wind_field(INDEX, "UGRD").unwrap();
        let v = find_wind_field(INDEX, "VGRD").unwrap();

        assert_eq!(
            u,
            ByteRange {
                start: 421_945_223,
                end: 422_905_871
            }
        );
        assert_eq!(u.size(), 960_649);
        assert_eq!(v.size(), 938_751);
    }

    #[test]
    fn a_missing_field_is_an_error() {
        assert!(find_wind_field("", "UGRD").is_err());
    }

    #[test]
    fn a_field_without_a_known_end_is_an_error() {
        let last_line = "1:0:d=2026122712:UGRD:10 m above ground:anl:";
        assert!(find_wind_field(last_line, "UGRD").is_err());
    }

    #[test]
    fn a_bad_start_byte_is_an_error() {
        let index = "1:abc:d=2026122712:UGRD:10 m above ground:anl:\n2:10:rest";
        assert!(find_wind_field(index, "UGRD").is_err());
    }
}
