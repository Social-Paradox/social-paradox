//! ST7789V2 135x240 TFT of the M5StickC Plus2.

use co2_core::{Flags, Reading};
use embedded_graphics::{
    mono_font::{
        ascii::{FONT_10X20, FONT_6X10},
        MonoTextStyle,
    },
    pixelcolor::Rgb565,
    prelude::*,
    text::{Alignment, Text},
};
use esp_idf_svc::hal::{
    delay::FreeRtos,
    gpio::{AnyIOPin, Gpio12, Gpio13, Gpio14, Gpio15, Gpio27, Gpio5, Output, PinDriver},
    spi::{config::Config as SpiConfig, SpiDeviceDriver, SpiDriver, SpiDriverConfig, SPI2},
    units::MegaHertz,
};
use mipidsi::{interface::SpiInterface, models::ST7789, options::ColorInversion, Builder, Display};

use crate::config;

type Iface<'buf> =
    SpiInterface<'buf, SpiDeviceDriver<'static, SpiDriver<'static>>, PinDriver<'static, Output>>;
type Panel<'buf> = Display<Iface<'buf>, ST7789, PinDriver<'static, Output>>;

/// Size of the SPI staging buffer that `mipidsi` batches pixels into.
pub const SPI_BUFFER_LEN: usize = 512;

const WIDTH: i32 = 135;

/// Display wiring of the M5StickC Plus2.
pub struct DisplayPins {
    pub sclk: Gpio13<'static>,
    pub mosi: Gpio15<'static>,
    pub cs: Gpio5<'static>,
    pub dc: Gpio14<'static>,
    pub rst: Gpio12<'static>,
    pub backlight: Gpio27<'static>,
}

pub struct Screen<'buf> {
    panel: Panel<'buf>,
    _backlight: PinDriver<'static, Output>,
}

impl<'buf> Screen<'buf> {
    pub fn new(
        spi: SPI2<'static>,
        pins: DisplayPins,
        buffer: &'buf mut [u8; SPI_BUFFER_LEN],
    ) -> anyhow::Result<Self> {
        let DisplayPins {
            sclk,
            mosi,
            cs,
            dc,
            rst,
            backlight,
        } = pins;
        let bus = SpiDriver::new(
            spi,
            sclk,
            mosi,
            None::<AnyIOPin<'static>>,
            &SpiDriverConfig::new(),
        )?;
        // CLK/MOSI on G13/G15 go through the GPIO matrix, which caps ESP32 SPI at ~26.7 MHz.
        let dev = SpiDeviceDriver::new(
            bus,
            Some(cs),
            &SpiConfig::new().baudrate(MegaHertz(26).into()),
        )?;
        let iface = SpiInterface::new(dev, PinDriver::output(dc)?, buffer);
        let panel = Builder::new(ST7789, iface)
            .reset_pin(PinDriver::output(rst)?)
            .display_size(135, 240)
            .display_offset(52, 40)
            .invert_colors(ColorInversion::Inverted)
            .init(&mut FreeRtos)
            .map_err(|e| anyhow::anyhow!("display init: {e:?}"))?;
        let mut bl = PinDriver::output(backlight)?;
        bl.set_high()?;
        Ok(Self {
            panel,
            _backlight: bl,
        })
    }

    pub fn hello(&mut self) -> anyhow::Result<()> {
        self.clear()?;
        self.text_center("hello", config::MAIN_NUMBER_Y, &FONT_10X20, Rgb565::WHITE)?;
        self.text_center("Social Paradox", 200, &FONT_6X10, Rgb565::CSS_GRAY)
    }

    /// M1 view: plain CO2 value and status. Colors and the large number come with M2.
    pub fn show(&mut self, reading: Option<&Reading>, flags: Flags) -> anyhow::Result<()> {
        self.clear()?;
        match reading {
            Some(r) => {
                self.text_center(
                    &r.co2_ppm.to_string(),
                    config::MAIN_NUMBER_Y,
                    &FONT_10X20,
                    Rgb565::WHITE,
                )?;
                self.text_center(
                    "ppm CO2",
                    config::MAIN_NUMBER_Y + 22,
                    &FONT_6X10,
                    Rgb565::CSS_GRAY,
                )?;
                let env = format!("{:.1} C  {:.0}%", r.temp_c, r.rh_pct);
                self.text_center(&env, 170, &FONT_6X10, Rgb565::CSS_GRAY)?;
            }
            None => self.text_center(
                "brak odczytu",
                config::MAIN_NUMBER_Y,
                &FONT_6X10,
                Rgb565::CSS_ORANGE,
            )?,
        }
        if flags.contains(Flags::WARMING_UP) {
            self.text_center("rozgrzewanie", 200, &FONT_6X10, Rgb565::CSS_GRAY)?;
        }
        if flags.contains(Flags::SENSOR_ERROR) {
            self.text_center("blad czujnika", 215, &FONT_6X10, Rgb565::CSS_ORANGE)?;
        }
        Ok(())
    }

    fn clear(&mut self) -> anyhow::Result<()> {
        self.panel
            .clear(Rgb565::BLACK)
            .map_err(|e| anyhow::anyhow!("clear: {e:?}"))
    }

    fn text_center(
        &mut self,
        s: &str,
        y: i32,
        font: &'static embedded_graphics::mono_font::MonoFont<'static>,
        color: Rgb565,
    ) -> anyhow::Result<()> {
        Text::with_alignment(
            s,
            Point::new(WIDTH / 2, y),
            MonoTextStyle::new(font, color),
            Alignment::Center,
        )
        .draw(&mut self.panel)
        .map(|_| ())
        .map_err(|e| anyhow::anyhow!("draw: {e:?}"))
    }
}
