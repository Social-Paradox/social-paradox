#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Flags(u8);

impl Flags {
    pub const WARMING_UP: Self = Self(1 << 0);
    pub const TIME_NOT_SET: Self = Self(1 << 1);
    pub const VENTILATING: Self = Self(1 << 2);
    pub const SENSOR_ERROR: Self = Self(1 << 3);

    pub const fn empty() -> Self {
        Self(0)
    }

    pub const fn bits(self) -> u8 {
        self.0
    }

    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    #[must_use]
    pub const fn with(self, other: Self, enabled: bool) -> Self {
        if enabled {
            Self(self.0 | other.0)
        } else {
            Self(self.0 & !other.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits_match_documented_layout() {
        assert_eq!(Flags::WARMING_UP.bits(), 0b0001);
        assert_eq!(Flags::TIME_NOT_SET.bits(), 0b0010);
        assert_eq!(Flags::VENTILATING.bits(), 0b0100);
        assert_eq!(Flags::SENSOR_ERROR.bits(), 0b1000);
    }

    #[test]
    fn with_sets_and_clears_single_flag() {
        let flags = Flags::empty()
            .with(Flags::WARMING_UP, true)
            .with(Flags::SENSOR_ERROR, true)
            .with(Flags::WARMING_UP, false);
        assert_eq!(flags, Flags::SENSOR_ERROR);
        assert!(flags.contains(Flags::SENSOR_ERROR));
        assert!(!flags.contains(Flags::WARMING_UP));
    }

    #[test]
    fn contains_requires_every_bit_of_a_combination() {
        let both = Flags::WARMING_UP.with(Flags::TIME_NOT_SET, true);
        assert!(both.contains(Flags::WARMING_UP.with(Flags::TIME_NOT_SET, true)));
        assert!(!Flags::WARMING_UP.contains(both));
    }
}
