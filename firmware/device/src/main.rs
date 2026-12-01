mod board;
mod config;
mod display;
mod error;
mod sensor;

use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use co2_core::csv;
use esp_idf_svc::hal::{
    i2c::{I2cConfig, I2cDriver},
    units::Hertz,
};

use crate::board::Board;
use crate::display::{Screen, SPI_BUFFER_LEN};

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let Board {
        power_hold: _power_hold,
        display,
        grove,
    } = Board::take()?;

    let mut spi_buffer = [0_u8; SPI_BUFFER_LEN];
    let mut screen = Screen::new(display, &mut spi_buffer)?;
    screen.hello()?;
    log::info!("Social Paradox firmware {}", env!("CARGO_PKG_VERSION"));

    let i2c = I2cDriver::new(
        grove.i2c,
        grove.sda,
        grove.scl,
        &I2cConfig::new().baudrate(Hertz(config::I2C_BAUD_HZ)),
    )?;
    println!("{}", csv::HEADER);
    let samples = sensor::spawn(i2c)?;

    let ui_tick = Duration::from_millis(config::UI_TICK_MS);
    loop {
        match samples.recv_timeout(ui_tick) {
            Ok(sample) => {
                println!("{}", csv::line(&sample));
                if let Err(error) = screen.show(&sample) {
                    log::warn!("display update failed: {error:#}");
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => anyhow::bail!("sensor thread stopped"),
        }
    }
}
