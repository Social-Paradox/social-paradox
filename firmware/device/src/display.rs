use co2_core::{Flags, Sample};
use embedded_graphics::{
    mono_font::{
        ascii::{FONT_10X20, FONT_6X10},
        MonoFont, MonoTextStyle,
    },
    pixelcolor::Rgb565,
    prelude::*,
    primitives::Rectangle,
    text::{Alignment, Baseline, Text, TextStyleBuilder},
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
const BAND_PADDING_PX: u32 = 1;

type Interface<'buf> =
    SpiInterface<'buf, SpiDeviceDriver<'static, SpiDriver<'static>>, PinDriver<'static, Output>>;
type Panel<'buf> = Display<Interface<'buf>, ST7789, PinDriver<'static, Output>>;

#[derive(Debug, Clone, Copy)]
enum Line {
    Main,
    Unit,
    Climate,
    Status,
    Error,
}

impl Line {
    const ALL: [Self; 5] = [
        Self::Main,
        Self::Unit,
        Self::Climate,
        Self::Status,
        Self::Error,
    ];

    const fn center_y(self) -> i32 {
        match self {
            Self::Main => MAIN_NUMBER_Y,
            Self::Unit => MAIN_NUMBER_Y + 22,
            Self::Climate => 170,
            Self::Status => 200,
            Self::Error => 215,
        }
    }

    const fn font(self) -> &'static MonoFont<'static> {
        match self {
            Self::Main => &FONT_10X20,
            Self::Unit | Self::Climate | Self::Status | Self::Error => &FONT_6X10,
        }
    }

    const fn index(self) -> usize {
        self as usize
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Content {
    text: String,
    color: Option<Rgb565>,
}

impl Content {
    fn new(text: impl Into<String>, color: Rgb565) -> Self {
        Self {
            text: text.into(),
            color: Some(color),
        }
    }

    fn blank() -> Self {
        Self::default()
    }
}

pub struct Screen<'buf> {
    panel: Panel<'buf>,
    shown: [Content; Line::ALL.len()],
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
        let mut panel = Builder::new(ST7789, interface)
            .reset_pin(PinDriver::output(pins.rst)?)
            .display_size(PANEL_WIDTH, PANEL_HEIGHT)
            .display_offset(PANEL_OFFSET_X, PANEL_OFFSET_Y)
            .invert_colors(ColorInversion::Inverted)
            .init(&mut FreeRtos)
            .debug_context("display init")?;
        panel.clear(Rgb565::BLACK).debug_context("display clear")?;
        let mut backlight = PinDriver::output(pins.backlight)?;
        backlight.set_high()?;
        Ok(Self {
            panel,
            shown: Default::default(),
            _backlight: backlight,
        })
    }

    pub fn hello(&mut self) -> anyhow::Result<()> {
        self.set(Line::Main, Content::new("hello", Rgb565::WHITE))?;
        self.set(
            Line::Status,
            Content::new("Social Paradox", Rgb565::CSS_GRAY),
        )
    }

    pub fn show(&mut self, sample: &Sample) -> anyhow::Result<()> {
        let (main, unit, climate) = match sample.reading {
            Some(reading) => (
                Content::new(reading.co2_ppm.to_string(), Rgb565::WHITE),
                Content::new("ppm CO2", Rgb565::CSS_GRAY),
                Content::new(
                    format!("{:.1} C  {:.0}%", reading.temp_c, reading.rh_pct),
                    Rgb565::CSS_GRAY,
                ),
            ),
            None => (
                Content::new("brak odczytu", Rgb565::CSS_ORANGE),
                Content::blank(),
                Content::blank(),
            ),
        };
        let status = if sample.flags.contains(Flags::WARMING_UP) {
            Content::new("rozgrzewanie", Rgb565::CSS_GRAY)
        } else {
            Content::blank()
        };
        let error = if sample.flags.contains(Flags::SENSOR_ERROR) {
            Content::new("blad czujnika", Rgb565::CSS_ORANGE)
        } else {
            Content::blank()
        };
        self.set(Line::Main, main)?;
        self.set(Line::Unit, unit)?;
        self.set(Line::Climate, climate)?;
        self.set(Line::Status, status)?;
        self.set(Line::Error, error)
    }

    fn set(&mut self, line: Line, content: Content) -> anyhow::Result<()> {
        if self.shown[line.index()] == content {
            return Ok(());
        }
        self.draw(line, &content)?;
        self.shown[line.index()] = content;
        Ok(())
    }

    fn draw(&mut self, line: Line, content: &Content) -> anyhow::Result<()> {
        let font = line.font();
        let band_height = font.character_size.height + 2 * BAND_PADDING_PX;
        let band_top = line.center_y() - i32::try_from(band_height / 2)?;
        let band = Rectangle::new(
            Point::new(0, band_top),
            Size::new(u32::from(PANEL_WIDTH), band_height),
        );
        self.panel
            .fill_solid(&band, Rgb565::BLACK)
            .debug_context("clear line")?;
        let Some(color) = content.color else {
            return Ok(());
        };
        let layout = TextStyleBuilder::new()
            .alignment(Alignment::Center)
            .baseline(Baseline::Middle)
            .build();
        Text::with_text_style(
            &content.text,
            Point::new(CENTER_X, line.center_y()),
            MonoTextStyle::new(font, color),
            layout,
        )
        .draw(&mut self.panel)
        .map(drop)
        .debug_context("draw line")
    }
}
