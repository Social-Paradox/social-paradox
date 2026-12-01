//! Social Paradox firmware for M5StickC Plus2 + SCD41 (M0/M1).
//!
//! M0: screen says hello, logs go to the USB serial console at 115200.
//! M1: finds the SCD41 on the Grove I2C bus, reads CO2/temperature/humidity every 5 s
//!     and prints CSV rows; re-initialises the sensor after repeated failures.

mod board;
mod config;
mod display;
mod sensor;

use std::thread;
use std::time::Duration;

use co2_core::{csv, Flags, Reading, SensorSupervisor, Step};
use esp_idf_svc::hal::{
    i2c::{I2cConfig, I2cDriver},
    peripherals::Peripherals,
    units::Hertz,
};

fn main() -> anyhow::Result<()> {
    // Required once so the ESP-IDF runtime patches link (esp-idf-template#71).
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let p = Peripherals::take()?;
    let _power = board::hold_power(p.pins.gpio4)?;
    let mut spi_buffer = [0u8; display::SPI_BUFFER_LEN];
    let pins = display::DisplayPins {
        sclk: p.pins.gpio13,
        mosi: p.pins.gpio15,
        cs: p.pins.gpio5,
        dc: p.pins.gpio14,
        rst: p.pins.gpio12,
        backlight: p.pins.gpio27,
    };
    let mut screen = display::Screen::new(p.spi2, pins, &mut spi_buffer)?;
    screen.hello()?;
    log::info!("Social Paradox firmware {}", env!("CARGO_PKG_VERSION"));

    // Grove port: yellow = SDA (G32), white = SCL (G33).
    let mut i2c = I2cDriver::new(
        p.i2c0,
        p.pins.gpio32,
        p.pins.gpio33,
        &I2cConfig::new().baudrate(Hertz(config::I2C_BAUD_HZ)),
    )?;
    let found = sensor::scan(&mut i2c);
    log::info!("I2C scan: {}", sensor::format_addresses(&found));
    if !found.contains(&sensor::SCD41_ADDR) {
        log::warn!("SCD41 (0x62) not found; will keep retrying");
    }

    let mut sensor = sensor::Scd41::new(i2c);
    let mut supervisor = SensorSupervisor::new(config::SUPERVISOR);
    let mut next_poll_ms = 0;

    println!("{}", csv::HEADER);
    loop {
        let now = board::millis();
        match supervisor.next_step(now) {
            Step::Init => match sensor.init() {
                Ok(serial) => {
                    log::info!("SCD41 serial {serial:#014x} started (periodic, 5 s)");
                    supervisor.init_succeeded(now);
                    next_poll_ms = now + config::POLL_INTERVAL_MS;
                }
                Err(e) => {
                    log::error!("SCD41 init failed: {e:?}");
                    supervisor.init_failed(now);
                    report(now, None, &supervisor, &mut screen);
                }
            },
            Step::Poll if now >= next_poll_ms => {
                next_poll_ms = now + config::POLL_INTERVAL_MS;
                match sensor.read_if_ready() {
                    Ok(Some(reading)) => {
                        supervisor.read_succeeded(now);
                        report(now, Some(&reading), &supervisor, &mut screen);
                    }
                    Ok(None) => supervisor.no_data(now),
                    Err(e) => {
                        log::warn!("SCD41 read failed: {e:?}");
                        supervisor.read_failed(now);
                        report(now, None, &supervisor, &mut screen);
                    }
                }
            }
            Step::Poll | Step::Wait => {}
        }
        thread::sleep(Duration::from_millis(config::LOOP_TICK_MS));
    }
}

fn report(
    now: u64,
    reading: Option<&Reading>,
    supervisor: &SensorSupervisor,
    screen: &mut display::Screen<'_>,
) {
    // Wall-clock time arrives with time sync (M3); until then timestamps are since boot.
    let flags = supervisor.flags(now).with(Flags::TIME_NOT_SET, true);
    println!("{}", csv::line(now, reading, flags));
    if let Err(e) = screen.show(reading, flags) {
        log::warn!("display update failed: {e:?}");
    }
}
