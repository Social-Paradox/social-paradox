use crate::Sample;

pub const HEADER: &str = "ms_since_boot,co2_ppm,temp_c,rh_pct,flags";

pub fn line(sample: &Sample) -> String {
    let ms = sample.ms_since_boot;
    let flags = sample.flags.bits();
    match sample.reading {
        Some(r) => format!("{ms},{},{:.2},{:.2},{flags}", r.co2_ppm, r.temp_c, r.rh_pct),
        None => format!("{ms},,,,{flags}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Flags, Reading};

    fn sample(reading: Option<Reading>, flags: Flags) -> Sample {
        Sample {
            ms_since_boot: 5012,
            reading,
            flags,
        }
    }

    #[test]
    fn reading_row_has_two_decimals_and_flag_bits() {
        let reading = Reading {
            co2_ppm: 812,
            temp_c: 21.456,
            rh_pct: 40.0,
        };
        let flags = Flags::WARMING_UP.with(Flags::TIME_NOT_SET, true);
        assert_eq!(
            line(&sample(Some(reading), flags)),
            "5012,812,21.46,40.00,3"
        );
    }

    #[test]
    fn negative_temperature_keeps_sign() {
        let reading = Reading {
            co2_ppm: 420,
            temp_c: -3.5,
            rh_pct: 80.25,
        };
        assert_eq!(
            line(&sample(Some(reading), Flags::empty())),
            "5012,420,-3.50,80.25,0"
        );
    }

    #[test]
    fn missing_reading_keeps_every_column() {
        let row = line(&sample(None, Flags::SENSOR_ERROR));
        assert_eq!(row, "5012,,,,8");
        assert_eq!(row.split(',').count(), HEADER.split(',').count());
    }
}
