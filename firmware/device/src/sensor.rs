use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use co2_core::{bus, Flags, Interval, NoData, Reading, Sample, SensorSupervisor, Step};
use esp_idf_svc::hal::{delay::FreeRtos, i2c::I2cDriver};
use scd4x::Scd4x;

use crate::board::millis_since_boot;
use crate::config::{self, MeasurementMode};
use crate::error::DebugContext;

pub const SCD41_ADDR: u8 = 0x62;

const SCAN_ADDRESSES: std::ops::RangeInclusive<u8> = 0x08..=0x77;
const SCAN_TIMEOUT_TICKS: u32 = 10;
const THREAD_NAME: &str = "scd41";
const THREAD_STACK_BYTES: usize = 8 * 1024;
const DRIVER_INVARIANT: &str = "SCD41 driver is only moved out inside fresh_driver";

type Driver = Scd4x<I2cDriver<'static>, FreeRtos>;

enum Event {
    Measured(Reading),
    Failed,
}

pub fn spawn(i2c: I2cDriver<'static>) -> anyhow::Result<Receiver<Sample>> {
    let (samples, receiver) = mpsc::channel();
    thread::Builder::new()
        .name(THREAD_NAME.to_owned())
        .stack_size(THREAD_STACK_BYTES)
        .spawn(move || run(i2c, &samples))?;
    Ok(receiver)
}

fn run(mut i2c: I2cDriver<'static>, samples: &Sender<Sample>) {
    let found = scan(&mut i2c);
    log::info!("I2C scan: {}", bus::describe_addresses(&found));
    if !found.contains(&SCD41_ADDR) {
        log::warn!("SCD41 ({SCD41_ADDR:#04x}) not found, retrying");
    }

    let mut sensor = Scd41::new(i2c, config::MEASUREMENT_MODE);
    let mut supervisor = SensorSupervisor::new(config::SUPERVISOR);
    let mut poll = Interval::new(config::POLL_INTERVAL_MS, 0);
    loop {
        let now = millis_since_boot();
        if let Some(event) = step(&mut sensor, &mut supervisor, &mut poll, now) {
            let sample = to_sample(now, event, &supervisor);
            if samples.send(sample).is_err() {
                return;
            }
        }
        thread::sleep(Duration::from_millis(config::SENSOR_TICK_MS));
    }
}

fn step(
    sensor: &mut Scd41,
    supervisor: &mut SensorSupervisor,
    poll: &mut Interval,
    now: u64,
) -> Option<Event> {
    match supervisor.next_step(now) {
        Step::Init => match sensor.start() {
            Ok(serial) => {
                log::info!("SCD41 {serial:#014x} started in {:?} mode", sensor.mode);
                supervisor.init_succeeded(now);
                poll.restart(now);
                None
            }
            Err(error) => {
                log::error!("SCD41 start failed: {error:#}");
                supervisor.init_failed(now);
                Some(Event::Failed)
            }
        },
        Step::Poll if poll.due(now) => match sensor.read_if_ready() {
            Ok(Some(reading)) => {
                supervisor.read_succeeded(now);
                Some(Event::Measured(reading))
            }
            Ok(None) => match supervisor.no_data(now) {
                NoData::Tolerated => None,
                NoData::SensorSilent => {
                    log::warn!("SCD41 silent, restarting");
                    Some(Event::Failed)
                }
            },
            Err(error) => {
                log::warn!("SCD41 read failed: {error:#}");
                supervisor.read_failed(now);
                Some(Event::Failed)
            }
        },
        Step::Poll | Step::Wait => None,
    }
}

fn to_sample(now: u64, event: Event, supervisor: &SensorSupervisor) -> Sample {
    let reading = match event {
        Event::Measured(reading) => Some(reading),
        Event::Failed => None,
    };
    Sample {
        ms_since_boot: now,
        reading,
        flags: supervisor.flags(now).with(Flags::TIME_NOT_SET, true),
    }
}

fn scan(i2c: &mut I2cDriver<'_>) -> Vec<u8> {
    SCAN_ADDRESSES
        .filter(|&address| i2c.write(address, &[], SCAN_TIMEOUT_TICKS).is_ok())
        .collect()
}

struct Scd41 {
    driver: Option<Driver>,
    mode: MeasurementMode,
}

impl Scd41 {
    fn new(i2c: I2cDriver<'static>, mode: MeasurementMode) -> Self {
        Self {
            driver: Some(Scd4x::new(i2c, FreeRtos)),
            mode,
        }
    }

    fn start(&mut self) -> anyhow::Result<u64> {
        let mode = self.mode;
        let driver = self.fresh_driver();
        stop_measurement_if_running(driver);
        driver.reinit().debug_context("reinit")?;
        let serial = driver.serial_number().debug_context("serial number")?;
        driver
            .set_temperature_offset(config::TEMP_OFFSET_C)
            .debug_context("temperature offset")?;
        driver
            .set_altitude(config::ALTITUDE_M)
            .debug_context("altitude")?;
        driver
            .set_automatic_self_calibration(config::AUTO_SELF_CALIBRATION)
            .debug_context("automatic self-calibration")?;
        begin_measurement(driver, mode)?;
        Ok(serial)
    }

    fn read_if_ready(&mut self) -> anyhow::Result<Option<Reading>> {
        let mode = self.mode;
        let driver = self.driver();
        if !driver.data_ready_status().debug_context("data ready")? {
            return Ok(None);
        }
        let measurement = driver.measurement().debug_context("measurement")?;
        if mode == MeasurementMode::SingleShot {
            begin_measurement(driver, mode)?;
        }
        Ok(Some(Reading {
            co2_ppm: measurement.co2,
            temp_c: measurement.temperature,
            rh_pct: measurement.humidity,
        }))
    }

    fn driver(&mut self) -> &mut Driver {
        self.driver.as_mut().expect(DRIVER_INVARIANT)
    }

    fn fresh_driver(&mut self) -> &mut Driver {
        let i2c = self.driver.take().expect(DRIVER_INVARIANT).destroy();
        self.driver.insert(Scd4x::new(i2c, FreeRtos))
    }
}

fn stop_measurement_if_running(driver: &mut Driver) {
    if let Err(error) = driver.stop_periodic_measurement() {
        log::debug!("SCD41 stop ignored (sensor already idle): {error:?}");
    }
}

fn begin_measurement(driver: &mut Driver, mode: MeasurementMode) -> anyhow::Result<()> {
    match mode {
        MeasurementMode::Periodic => driver
            .start_periodic_measurement()
            .debug_context("start periodic measurement"),
        MeasurementMode::SingleShot => driver
            .measure_single_shot_non_blocking()
            .debug_context("trigger single-shot measurement"),
    }
}
