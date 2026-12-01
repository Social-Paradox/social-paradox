use std::ops::RangeInclusive;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use co2_core::scd41::{self, Scd41};
use co2_core::{bus, Flags, Monitor, Sample};
use esp_idf_svc::hal::{delay::FreeRtos, i2c::I2cDriver};

use crate::board::millis_since_boot;
use crate::config;

const SCAN_ADDRESSES: RangeInclusive<u8> = 0x08..=0x77;
const SCAN_TIMEOUT_TICKS: u32 = 10;
const THREAD_NAME: &str = "scd41";
const THREAD_STACK_BYTES: usize = 8 * 1024;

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
    if !found.contains(&scd41::ADDRESS) {
        log::warn!("SCD41 ({:#04x}) not found, retrying", scd41::ADDRESS);
    }

    let mut sensor = Scd41::new(i2c, FreeRtos, config::SENSOR_SETTINGS);
    let mut monitor = Monitor::new(config::MONITOR);
    loop {
        if let Some(mut sample) = monitor.tick(&mut sensor, millis_since_boot()) {
            sample.flags = sample.flags.with(Flags::TIME_NOT_SET, true);
            if samples.send(sample).is_err() {
                return;
            }
        }
        let sleep_ms = monitor.ms_until_next_tick(millis_since_boot());
        thread::sleep(Duration::from_millis(sleep_ms));
    }
}

fn scan(i2c: &mut I2cDriver<'_>) -> Vec<u8> {
    SCAN_ADDRESSES
        .filter(|&address| i2c.write(address, &[], SCAN_TIMEOUT_TICKS).is_ok())
        .collect()
}
