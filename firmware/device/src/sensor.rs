//! SCD41 on the Grove I2C bus.

use co2_core::Reading;
use esp_idf_svc::hal::{delay::FreeRtos, i2c::I2cDriver};
use scd4x::Scd4x;

use crate::config;

pub const SCD41_ADDR: u8 = 0x62;

type Driver = Scd4x<I2cDriver<'static>, FreeRtos>;

/// Returns every 7-bit address that acknowledges an empty write.
pub fn scan(i2c: &mut I2cDriver<'_>) -> Vec<u8> {
    (0x08..=0x77)
        .filter(|&addr| i2c.write(addr, &[], 10).is_ok())
        .collect()
}

pub fn format_addresses(addrs: &[u8]) -> String {
    if addrs.is_empty() {
        return "no devices".into();
    }
    addrs
        .iter()
        .map(|a| format!("{a:#04x}"))
        .collect::<Vec<_>>()
        .join(", ")
}

pub struct Scd41 {
    // Always Some between calls; taken only while rebuilding the driver in init().
    driver: Option<Driver>,
}

impl Scd41 {
    pub fn new(i2c: I2cDriver<'static>) -> Self {
        Self {
            driver: Some(Scd4x::new(i2c, FreeRtos)),
        }
    }

    /// Full (re)start: stop any measurement left running from before a reset, reload
    /// EEPROM settings, apply RAM-only configuration and start periodic measurement.
    /// Nothing is written to the sensor's EEPROM (limited write endurance).
    /// Returns the sensor serial number.
    pub fn init(&mut self) -> anyhow::Result<u64> {
        // A fresh driver forgets its "running" state, so a stop that failed on the bus
        // cannot lock us out of idle-only commands.
        let i2c = self.driver.take().expect("driver present").destroy();
        let d = self.driver.insert(Scd4x::new(i2c, FreeRtos));

        let _ = d.stop_periodic_measurement(); // blocks 500 ms; errors if the sensor was idle
        d.reinit().map_err(|e| anyhow::anyhow!("reinit: {e:?}"))?;
        let serial = d
            .serial_number()
            .map_err(|e| anyhow::anyhow!("serial: {e:?}"))?;
        d.set_temperature_offset(config::TEMP_OFFSET_C)
            .map_err(|e| anyhow::anyhow!("temperature offset: {e:?}"))?;
        d.set_altitude(config::ALTITUDE_M)
            .map_err(|e| anyhow::anyhow!("altitude: {e:?}"))?;
        // ASC stays at its factory default (enabled); not touched here.
        d.start_periodic_measurement()
            .map_err(|e| anyhow::anyhow!("start: {e:?}"))?;
        Ok(serial)
    }

    /// Reads a measurement only when the sensor reports one ready (no stale reads).
    pub fn read_if_ready(&mut self) -> anyhow::Result<Option<Reading>> {
        let d = self.driver.as_mut().expect("driver present");
        if !d
            .data_ready_status()
            .map_err(|e| anyhow::anyhow!("data ready: {e:?}"))?
        {
            return Ok(None);
        }
        let m = d
            .measurement()
            .map_err(|e| anyhow::anyhow!("measurement: {e:?}"))?;
        Ok(Some(Reading {
            co2_ppm: m.co2,
            temp_c: m.temperature,
            rh_pct: m.humidity,
        }))
    }
}
