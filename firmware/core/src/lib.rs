pub mod csv;
pub mod flags;
pub mod supervisor;

pub use flags::Flags;
pub use supervisor::{SensorSupervisor, Step, SupervisorConfig};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reading {
    pub co2_ppm: u16,
    pub temp_c: f32,
    pub rh_pct: f32,
}
