//! M5StickC Plus2 board specifics.

use esp_idf_svc::hal::gpio::{Gpio4, Output, PinDriver};

/// Drives HOLD (G4) high so the board stays powered on battery. Keep the returned
/// driver alive for the whole program: dropping it releases the pin and powers off.
pub fn hold_power(pin: Gpio4<'static>) -> anyhow::Result<PinDriver<'static, Output>> {
    let mut hold = PinDriver::output(pin)?;
    hold.set_high()?;
    Ok(hold)
}

/// Milliseconds since boot (esp_timer, monotonic).
pub fn millis() -> u64 {
    // SAFETY: esp_timer_get_time has no preconditions once the system is running.
    let us = unsafe { esp_idf_svc::sys::esp_timer_get_time() };
    (us / 1000) as u64
}
