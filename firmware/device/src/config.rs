use co2_core::SupervisorConfig;

pub const ALTITUDE_M: u16 = 220;

pub const TEMP_OFFSET_C: f32 = 4.0;

pub const POLL_INTERVAL_MS: u64 = 1_000;

pub const LOOP_TICK_MS: u64 = 20;

pub const SUPERVISOR: SupervisorConfig = SupervisorConfig {
    warmup_ms: 180_000,
    stale_after_ms: 15_000,
    max_failures: 3,
    init_retry_ms: 10_000,
};

pub const I2C_BAUD_HZ: u32 = 100_000;

pub const MAIN_NUMBER_Y: i32 = 70;
