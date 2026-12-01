use co2_core::SupervisorConfig;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeasurementMode {
    Periodic,
    SingleShot,
}

pub const MEASUREMENT_MODE: MeasurementMode = if cfg!(feature = "single-shot") {
    MeasurementMode::SingleShot
} else {
    MeasurementMode::Periodic
};

pub const ALTITUDE_M: u16 = 220;
pub const TEMP_OFFSET_C: f32 = 4.0;
pub const AUTO_SELF_CALIBRATION: bool = true;

pub const I2C_BAUD_HZ: u32 = 100_000;
pub const POLL_INTERVAL_MS: u64 = 1_000;
pub const SENSOR_TICK_MS: u64 = 50;
pub const UI_TICK_MS: u64 = 20;

pub const SUPERVISOR: SupervisorConfig = SupervisorConfig {
    warmup_ms: 180_000,
    silence_limit_ms: 15_000,
    max_consecutive_failures: 3,
    init_retry_ms: 10_000,
};

pub const MAIN_NUMBER_Y: i32 = 70;
