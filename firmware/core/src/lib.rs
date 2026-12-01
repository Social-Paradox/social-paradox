//! Hardware-independent logic of the Social Paradox CO2 meter.
//!
//! Everything here is plain Rust with no ESP-IDF dependency, so it is unit-tested on the
//! host with `cargo test` (run from `firmware/core`).

pub mod csv;
pub mod flags;
pub mod supervisor;

pub use flags::Flags;
pub use supervisor::{SensorSupervisor, Step, SupervisorConfig};

/// One converted measurement from the CO2 sensor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reading {
    pub co2_ppm: u16,
    pub temp_c: f32,
    pub rh_pct: f32,
}
