use co2_core::scd41::Settings;
use co2_core::{MeasurementMode, MonitorConfig, SupervisorConfig};

pub const MEASUREMENT_MODE: MeasurementMode = if cfg!(feature = "single-shot") {
    MeasurementMode::SingleShot
} else {
    MeasurementMode::Periodic
};

pub const SENSOR_SETTINGS: Settings = Settings {
    temperature_offset_c: 4.0,
    altitude_m: 220,
    automatic_self_calibration: true,
};

pub const MONITOR: MonitorConfig = MonitorConfig {
    mode: MEASUREMENT_MODE,
    poll_interval_ms: 1_000,
    supervisor: SupervisorConfig {
        warmup_ms: 180_000,
        silence_limit_ms: 15_000,
        max_consecutive_failures: 3,
        init_retry_ms: 10_000,
    },
};

pub const I2C_BAUD_HZ: u32 = 100_000;
pub const UI_TICK_MS: u64 = 20;

pub const MAIN_NUMBER_Y: i32 = 70;
