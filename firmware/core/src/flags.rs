//! Status flags attached to every measurement (serial CSV now, BLE/server payload later).
//!
//! Bit layout follows the draft in `docs/brief-firmware.md` (M3). It is not a frozen
//! contract yet: change it together with `docs/ble-protocol.md` once that exists.

/// Bit set of measurement status flags.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Flags(u8);

impl Flags {
    /// Sensor started recently; readings may be less accurate.
    pub const WARMING_UP: u8 = 1 << 0;
    /// Wall-clock time is not set; timestamps are relative to boot.
    pub const TIME_NOT_SET: u8 = 1 << 1;
    /// Ventilation (an open window) is in progress.
    pub const VENTILATING: u8 = 1 << 2;
    /// The sensor failed to deliver this reading or is being re-initialised.
    pub const SENSOR_ERROR: u8 = 1 << 3;

    pub const fn empty() -> Self {
        Self(0)
    }

    pub const fn bits(self) -> u8 {
        self.0
    }

    pub const fn contains(self, bit: u8) -> bool {
        self.0 & bit == bit
    }

    #[must_use]
    pub const fn with(self, bit: u8, on: bool) -> Self {
        if on {
            Self(self.0 | bit)
        } else {
            Self(self.0 & !bit)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits_match_documented_layout() {
        assert_eq!(Flags::WARMING_UP, 0b0001);
        assert_eq!(Flags::TIME_NOT_SET, 0b0010);
        assert_eq!(Flags::VENTILATING, 0b0100);
        assert_eq!(Flags::SENSOR_ERROR, 0b1000);
    }

    #[test]
    fn with_sets_and_clears_single_bit() {
        let f = Flags::empty()
            .with(Flags::WARMING_UP, true)
            .with(Flags::SENSOR_ERROR, true)
            .with(Flags::WARMING_UP, false);
        assert_eq!(f.bits(), Flags::SENSOR_ERROR);
        assert!(f.contains(Flags::SENSOR_ERROR));
        assert!(!f.contains(Flags::WARMING_UP));
    }
}
