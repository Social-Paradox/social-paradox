//! Serial CSV output: `ms_since_boot,co2_ppm,temp_c,rh_pct,flags`.

use crate::{Flags, Reading};

pub const HEADER: &str = "ms_since_boot,co2_ppm,temp_c,rh_pct,flags";

/// Formats one CSV row. Without a reading (sensor error) the value columns stay empty,
/// so every row still has five columns and the time series keeps its gaps visible.
pub fn line(ms_since_boot: u64, reading: Option<&Reading>, flags: Flags) -> String {
    match reading {
        Some(r) => format!(
            "{ms_since_boot},{},{:.2},{:.2},{}",
            r.co2_ppm,
            r.temp_c,
            r.rh_pct,
            flags.bits()
        ),
        None => format!("{ms_since_boot},,,,{}", flags.bits()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_row_has_two_decimals_and_flag_bits() {
        let r = Reading {
            co2_ppm: 812,
            temp_c: 21.456,
            rh_pct: 40.0,
        };
        let flags = Flags::empty()
            .with(Flags::WARMING_UP, true)
            .with(Flags::TIME_NOT_SET, true);
        assert_eq!(line(5012, Some(&r), flags), "5012,812,21.46,40.00,3");
    }

    #[test]
    fn negative_temperature_keeps_sign() {
        let r = Reading {
            co2_ppm: 420,
            temp_c: -3.5,
            rh_pct: 80.25,
        };
        assert_eq!(line(1, Some(&r), Flags::empty()), "1,420,-3.50,80.25,0");
    }

    #[test]
    fn missing_reading_keeps_five_columns() {
        let flags = Flags::empty().with(Flags::SENSOR_ERROR, true);
        let row = line(15000, None, flags);
        assert_eq!(row, "15000,,,,8");
        assert_eq!(row.split(',').count(), HEADER.split(',').count());
    }
}
