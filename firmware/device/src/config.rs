//! Compile-time configuration. Values the app will change at runtime (thresholds,
//! altitude, temperature offset) move to persistent config with the config milestone.

use co2_core::SupervisorConfig;

/// Sensor mounting altitude in metres (Kraków ~220 m a.s.l.). Set in RAM on every start.
pub const ALTITUDE_M: u16 = 220;

/// SCD41 temperature offset in °C (Sensirion default 4.0). Calibrated later against a
/// reference thermometer; set in RAM on every start, never persisted in a loop.
pub const TEMP_OFFSET_C: f32 = 4.0;

/// How often to ask the sensor whether a new measurement is ready (sensor produces one
/// every 5 s in periodic mode).
pub const POLL_INTERVAL_MS: u64 = 1_000;

/// Main loop tick: yields to FreeRTOS between scheduled jobs.
pub const LOOP_TICK_MS: u64 = 20;

pub const SUPERVISOR: SupervisorConfig = SupervisorConfig {
    warmup_ms: 180_000,
    stale_after_ms: 15_000,
    max_failures: 3,
    init_retry_ms: 10_000,
};

/// I2C bus speed for the Grove port (SCD41 supports up to 400 kHz; 100 kHz is safe on cables).
pub const I2C_BAUD_HZ: u32 = 100_000;

/// Vertical position of the main CO2 number. Adjust per device: this unit has a dead
/// pixel row across the middle of the panel.
pub const MAIN_NUMBER_Y: i32 = 70;
