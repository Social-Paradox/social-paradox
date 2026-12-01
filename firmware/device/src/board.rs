use esp_idf_svc::hal::gpio::{Gpio4, Output, PinDriver};

pub fn hold_power(pin: Gpio4<'static>) -> anyhow::Result<PinDriver<'static, Output>> {
    let mut hold = PinDriver::output(pin)?;
    hold.set_high()?;
    Ok(hold)
}

pub fn millis() -> u64 {
    let us = unsafe { esp_idf_svc::sys::esp_timer_get_time() };
    (us / 1000) as u64
}
