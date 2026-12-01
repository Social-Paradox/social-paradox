use co2_core::{Flags, Sample};
use embedded_graphics::{
    mono_font::{
        ascii::{FONT_10X20, FONT_6X10},
        MonoFont, MonoTextStyle,
    },
    pixelcolor::Rgb565,
    prelude::*,
    text::{Alignment, Text},
};
use esp_idf_svc::hal::{
    delay::FreeRtos,
    gpio::{AnyIOPin, Output, PinDriver},
    spi::{config::Config as SpiConfig, SpiDeviceDriver, SpiDriver, SpiDriverConfig},
    units::Hertz,
};
use mipidsi::{interface::SpiInterface, models::ST7789, options::ColorInversion, Builder, Display};

use crate::board::{
    DisplayPins, GPIO_MATRIX_SPI_MAX_HZ, PANEL_HEIGHT, PANEL_OFFSET_X, PANEL_OFFSET_Y, PANEL_WIDTH,
};
use crate::config::MAIN_NUMBER_Y;
use crate::error::DebugContext;

pub const SPI_BUFFER_LEN: usize = 512;

const CENTER_X: i32 = PANEL_WIDTH as i32 / 2;
const UNIT_Y: i32 = MAIN_NUMBER_Y + 22;
const CLIMATE_Y: i32 = 170;
const WARMUP_Y: i32 = 200;
const ERROR_Y: i32 = 215;
const FOOTER_Y: i32 = 200;

type Interface<'buf> =
    SpiInterface<'buf, SpiDeviceDriver<'static, SpiDriver<'static>>, PinDriver<'static, Output>>;
type Panel<'buf> = Display<Interface<'buf>, ST7789, PinDriver<'static, Output>>;

pub struct Screen<'buf> {
    panel: Panel<'buf>,
    _backlight: PinDriver<'static, Output>,
}

impl<'buf> Screen<'buf> {
    pub fn new(pins: DisplayPins, buffer: &'buf mut [u8; SPI_BUFFER_LEN]) -> anyhow::Result<Self> {
        let bus = SpiDriver::new(
            pins.spi,
            pins.sclk,
            pins.mosi,
            None::<AnyIOPin<'static>>,
            &SpiDriverConfig::new(),
        )?;
        let device = SpiDeviceDriver::new(
            bus,
            Some(pins.cs),
            &SpiConfig::new().baudrate(Hertz(GPIO_MATRIX_SPI_MAX_HZ)),
        )?;
        let interface = SpiInterface::new(device, PinDriver::output(pins.dc)?, buffer);
        let panel = Builder::new(ST7789, interface)
            .reset_pin(PinDriver::output(pins.rst)?)
            .display_size(PANEL_WIDTH, PANEL_HEIGHT)
            .display_offset(PANEL_OFFSET_X, PANEL_OFFSET_Y)
            .invert_colors(ColorInversion::Inverted)
            .init(&mut FreeRtos)
            .debug_context("display init")?;
        let mut backlight = PinDriver::output(pins.backlight)?;
        backlight.set_high()?;
        Ok(Self {
            panel,
            _backlight: backlight,
        })
    }

    pub fn hello(&mut self) -> anyhow::Result<()> {
        self.clear()?;
        self.centered("hello", MAIN_NUMBER_Y, &FONT_10X20, Rgb565::WHITE)?;
        self.centered("Social Paradox", FOOTER_Y, &FONT_6X10, Rgb565::CSS_GRAY)
    }

    pub fn show(&mut self, sample: &Sample) -> anyhow::Result<()> {
        self.clear()?;
        match sample.reading {
            Some(reading) => {
                let co2 = reading.co2_ppm.to_string();
                self.centered(&co2, MAIN_NUMBER_Y, &FONT_10X20, Rgb565::WHITE)?;
                self.centered("ppm CO2", UNIT_Y, &FONT_6X10, Rgb565::CSS_GRAY)?;
                let climate = format!("{:.1} C  {:.0}%", reading.temp_c, reading.rh_pct);
                self.centered(&climate, CLIMATE_Y, &FONT_6X10, Rgb565::CSS_GRAY)?;
            }
            None => self.centered(
                "brak odczytu",
                MAIN_NUMBER_Y,
                &FONT_6X10,
                Rgb565::CSS_ORANGE,
            )?,
        }
        if sample.flags.contains(Flags::WARMING_UP) {
            self.centered("rozgrzewanie", WARMUP_Y, &FONT_6X10, Rgb565::CSS_GRAY)?;
        }
        if sample.flags.contains(Flags::SENSOR_ERROR) {
            self.centered("blad czujnika", ERROR_Y, &FONT_6X10, Rgb565::CSS_ORANGE)?;
        }
        Ok(())
    }

    fn clear(&mut self) -> anyhow::Result<()> {
        self.panel.clear(Rgb565::BLACK).debug_context("clear")
    }

    fn centered(
        &mut self,
        text: &str,
        y: i32,
        font: &'static MonoFont<'static>,
        color: Rgb565,
    ) -> anyhow::Result<()> {
        let style = MonoTextStyle::new(font, color);
        Text::with_alignment(text, Point::new(CENTER_X, y), style, Alignment::Center)
            .draw(&mut self.panel)
            .map(drop)
            .debug_context("draw text")
    }
}
