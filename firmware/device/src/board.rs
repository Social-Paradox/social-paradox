use esp_idf_svc::hal::{
    gpio::{Gpio12, Gpio13, Gpio14, Gpio15, Gpio27, Gpio32, Gpio33, Gpio5, Output, PinDriver},
    i2c::I2C0,
    peripherals::Peripherals,
    spi::SPI2,
};

pub const PANEL_WIDTH: u16 = 135;
pub const PANEL_HEIGHT: u16 = 240;
pub const PANEL_OFFSET_X: u16 = 52;
pub const PANEL_OFFSET_Y: u16 = 40;
pub const GPIO_MATRIX_SPI_MAX_HZ: u32 = 26_000_000;

pub struct DisplayPins {
    pub spi: SPI2<'static>,
    pub sclk: Gpio13<'static>,
    pub mosi: Gpio15<'static>,
    pub cs: Gpio5<'static>,
    pub dc: Gpio14<'static>,
    pub rst: Gpio12<'static>,
    pub backlight: Gpio27<'static>,
}

pub struct GrovePort {
    pub i2c: I2C0<'static>,
    pub sda: Gpio32<'static>,
    pub scl: Gpio33<'static>,
}

pub struct Board {
    pub power_hold: PinDriver<'static, Output>,
    pub display: DisplayPins,
    pub grove: GrovePort,
}

impl Board {
    pub fn take() -> anyhow::Result<Self> {
        let peripherals = Peripherals::take()?;
        let pins = peripherals.pins;
        let mut power_hold = PinDriver::output(pins.gpio4)?;
        power_hold.set_high()?;
        Ok(Self {
            power_hold,
            display: DisplayPins {
                spi: peripherals.spi2,
                sclk: pins.gpio13,
                mosi: pins.gpio15,
                cs: pins.gpio5,
                dc: pins.gpio14,
                rst: pins.gpio12,
                backlight: pins.gpio27,
            },
            grove: GrovePort {
                i2c: peripherals.i2c0,
                sda: pins.gpio32,
                scl: pins.gpio33,
            },
        })
    }
}

pub fn millis_since_boot() -> u64 {
    let micros = unsafe { esp_idf_svc::sys::esp_timer_get_time() };
    u64::try_from(micros / 1_000).unwrap_or_default()
}
