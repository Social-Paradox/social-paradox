use embedded_hal::delay::DelayNs;
use embedded_hal::i2c::I2c;

use crate::monitor::{Co2Sensor, MeasurementMode};
use crate::Reading;

pub const ADDRESS: u8 = 0x62;

const WORD_LEN: usize = 3;
const CRC_POLYNOMIAL: u8 = 0x31;
const CRC_INIT: u8 = 0xFF;
const DATA_READY_MASK: u16 = 0x07FF;
const FULL_SCALE: f32 = 65_535.0;
const TEMPERATURE_SPAN_C: f32 = 175.0;
const TEMPERATURE_MIN_C: f32 = -45.0;
const HUMIDITY_SPAN_PCT: f32 = 100.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error<E> {
    I2c(E),
    Crc,
}

impl<E> From<E> for Error<E> {
    fn from(error: E) -> Self {
        Self::I2c(error)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    pub temperature_offset_c: f32,
    pub altitude_m: u16,
    pub automatic_self_calibration: bool,
}

#[derive(Debug, Clone, Copy)]
enum Command {
    StartPeriodicMeasurement,
    ReadMeasurement,
    StopPeriodicMeasurement,
    SetTemperatureOffset,
    SetSensorAltitude,
    SetAutomaticSelfCalibration,
    GetDataReadyStatus,
    GetSerialNumber,
    Reinit,
    MeasureSingleShot,
}

impl Command {
    const fn code(self) -> u16 {
        match self {
            Self::StartPeriodicMeasurement => 0x21B1,
            Self::ReadMeasurement => 0xEC05,
            Self::StopPeriodicMeasurement => 0x3F86,
            Self::SetTemperatureOffset => 0x241D,
            Self::SetSensorAltitude => 0x2427,
            Self::SetAutomaticSelfCalibration => 0x2416,
            Self::GetDataReadyStatus => 0xE4B8,
            Self::GetSerialNumber => 0x3682,
            Self::Reinit => 0x3646,
            Self::MeasureSingleShot => 0x219D,
        }
    }

    const fn execution_ms(self) -> u32 {
        match self {
            Self::StartPeriodicMeasurement | Self::MeasureSingleShot => 0,
            Self::StopPeriodicMeasurement => 500,
            Self::Reinit => 30,
            Self::ReadMeasurement
            | Self::SetTemperatureOffset
            | Self::SetSensorAltitude
            | Self::SetAutomaticSelfCalibration
            | Self::GetDataReadyStatus
            | Self::GetSerialNumber => 1,
        }
    }
}

pub struct Scd41<I2C, D> {
    i2c: I2C,
    delay: D,
    settings: Settings,
}

impl<I2C: I2c, D: DelayNs> Scd41<I2C, D> {
    pub const fn new(i2c: I2C, delay: D, settings: Settings) -> Self {
        Self {
            i2c,
            delay,
            settings,
        }
    }

    fn stop_measurement_if_running(&mut self) {
        let command = Command::StopPeriodicMeasurement;
        if let Err(error) = self.i2c.write(ADDRESS, &command.code().to_be_bytes()) {
            log::debug!("SCD41 stop ignored, sensor already idle: {error:?}");
        }
        self.delay.delay_ms(command.execution_ms());
    }

    fn send(&mut self, command: Command) -> Result<(), Error<I2C::Error>> {
        self.i2c.write(ADDRESS, &command.code().to_be_bytes())?;
        self.delay.delay_ms(command.execution_ms());
        Ok(())
    }

    fn send_with_argument(
        &mut self,
        command: Command,
        argument: u16,
    ) -> Result<(), Error<I2C::Error>> {
        let [command_hi, command_lo] = command.code().to_be_bytes();
        let [argument_hi, argument_lo] = argument.to_be_bytes();
        let frame = [
            command_hi,
            command_lo,
            argument_hi,
            argument_lo,
            crc8(&[argument_hi, argument_lo]),
        ];
        self.i2c.write(ADDRESS, &frame)?;
        self.delay.delay_ms(command.execution_ms());
        Ok(())
    }

    fn query<const WORDS: usize>(
        &mut self,
        command: Command,
    ) -> Result<[u16; WORDS], Error<I2C::Error>> {
        self.send(command)?;
        let mut raw = [[0_u8; WORD_LEN]; WORDS];
        self.i2c.read(ADDRESS, raw.as_flattened_mut())?;
        let mut words = [0_u16; WORDS];
        for (word, [hi, lo, crc]) in words.iter_mut().zip(raw) {
            if crc8(&[hi, lo]) != crc {
                return Err(Error::Crc);
            }
            *word = u16::from_be_bytes([hi, lo]);
        }
        Ok(words)
    }

    fn begin_measurement(&mut self, mode: MeasurementMode) -> Result<(), Error<I2C::Error>> {
        match mode {
            MeasurementMode::Periodic => self.send(Command::StartPeriodicMeasurement),
            MeasurementMode::SingleShot => self.send(Command::MeasureSingleShot),
        }
    }
}

impl<I2C: I2c, D: DelayNs> Co2Sensor for Scd41<I2C, D> {
    type Error = Error<I2C::Error>;

    fn start(&mut self, mode: MeasurementMode) -> Result<u64, Self::Error> {
        self.stop_measurement_if_running();
        self.send(Command::Reinit)?;
        let serial = self.query::<3>(Command::GetSerialNumber)?;
        let settings = self.settings;
        self.send_with_argument(
            Command::SetTemperatureOffset,
            encode_temperature_offset(settings.temperature_offset_c),
        )?;
        self.send_with_argument(Command::SetSensorAltitude, settings.altitude_m)?;
        self.send_with_argument(
            Command::SetAutomaticSelfCalibration,
            u16::from(settings.automatic_self_calibration),
        )?;
        self.begin_measurement(mode)?;
        Ok(serial
            .iter()
            .fold(0_u64, |acc, &word| (acc << 16) | u64::from(word)))
    }

    fn read_if_ready(&mut self) -> Result<Option<Reading>, Self::Error> {
        let [status] = self.query::<1>(Command::GetDataReadyStatus)?;
        if status & DATA_READY_MASK == 0 {
            return Ok(None);
        }
        let [co2, temperature, humidity] = self.query::<3>(Command::ReadMeasurement)?;
        Ok(Some(Reading {
            co2_ppm: co2,
            temp_c: TEMPERATURE_MIN_C + TEMPERATURE_SPAN_C * f32::from(temperature) / FULL_SCALE,
            rh_pct: HUMIDITY_SPAN_PCT * f32::from(humidity) / FULL_SCALE,
        }))
    }

    fn trigger_single_shot(&mut self) -> Result<(), Self::Error> {
        self.send(Command::MeasureSingleShot)
    }
}

fn encode_temperature_offset(offset_c: f32) -> u16 {
    let scaled = offset_c.clamp(0.0, TEMPERATURE_SPAN_C) * FULL_SCALE / TEMPERATURE_SPAN_C;
    scaled.round() as u16
}

pub fn crc8(bytes: &[u8]) -> u8 {
    bytes.iter().fold(CRC_INIT, |crc, &byte| {
        (0..8).fold(crc ^ byte, |crc, _| {
            if crc & 0x80 == 0 {
                crc << 1
            } else {
                (crc << 1) ^ CRC_POLYNOMIAL
            }
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use embedded_hal::i2c::ErrorKind;
    use embedded_hal_mock::eh1::delay::NoopDelay;
    use embedded_hal_mock::eh1::i2c::{Mock, Transaction};

    const SETTINGS: Settings = Settings {
        temperature_offset_c: 4.0,
        altitude_m: 220,
        automatic_self_calibration: true,
    };

    fn word(value: u16) -> Vec<u8> {
        let [hi, lo] = value.to_be_bytes();
        vec![hi, lo, crc8(&[hi, lo])]
    }

    fn command(code: u16) -> Transaction {
        Transaction::write(ADDRESS, code.to_be_bytes().to_vec())
    }

    fn command_with(code: u16, argument: u16) -> Transaction {
        let mut frame = code.to_be_bytes().to_vec();
        frame.extend(word(argument));
        Transaction::write(ADDRESS, frame)
    }

    fn response(words: &[u16]) -> Transaction {
        Transaction::read(ADDRESS, words.iter().flat_map(|&w| word(w)).collect())
    }

    fn with_bus(expectations: &[Transaction], test: impl FnOnce(&mut Scd41<Mock, NoopDelay>)) {
        let mut bus = Mock::new(expectations);
        let mut sensor = Scd41::new(bus.clone(), NoopDelay, SETTINGS);
        test(&mut sensor);
        bus.done();
    }

    fn start_sequence(stop: Transaction, last: Transaction) -> Vec<Transaction> {
        vec![
            stop,
            command(0x3646),
            command(0x3682),
            response(&[0x63A4, 0x3D07, 0x3B2C]),
            command_with(0x241D, 1498),
            command_with(0x2427, 220),
            command_with(0x2416, 1),
            last,
        ]
    }

    #[test]
    fn crc_matches_sensirion_reference_vector() {
        assert_eq!(crc8(&[0xBE, 0xEF]), 0x92);
    }

    #[test]
    fn start_configures_ram_settings_and_never_persists() {
        let expectations = start_sequence(command(0x3F86), command(0x21B1));
        with_bus(&expectations, |sensor| {
            assert_eq!(
                sensor.start(MeasurementMode::Periodic),
                Ok(0x63A4_3D07_3B2C)
            );
        });
    }

    #[test]
    fn start_proceeds_when_idle_sensor_rejects_stop() {
        let stop = command(0x3F86).with_error(ErrorKind::Other);
        let expectations = start_sequence(stop, command(0x219D));
        with_bus(&expectations, |sensor| {
            assert!(sensor.start(MeasurementMode::SingleShot).is_ok());
        });
    }

    #[test]
    fn not_ready_status_returns_no_reading() {
        let expectations = [command(0xE4B8), response(&[0x8000])];
        with_bus(&expectations, |sensor| {
            assert_eq!(sensor.read_if_ready(), Ok(None));
        });
    }

    #[test]
    fn ready_measurement_converts_datasheet_example() {
        let expectations = [
            command(0xE4B8),
            response(&[0x8006]),
            command(0xEC05),
            response(&[0x01F4, 0x6667, 0x5EB9]),
        ];
        with_bus(&expectations, |sensor| {
            let reading = sensor.read_if_ready().unwrap().unwrap();
            assert_eq!(reading.co2_ppm, 500);
            assert!((reading.temp_c - 25.0).abs() < 0.01);
            assert!((reading.rh_pct - 37.0).abs() < 0.01);
        });
    }

    #[test]
    fn corrupted_word_is_rejected() {
        let expectations = [
            command(0xE4B8),
            Transaction::read(ADDRESS, vec![0x80, 0x06, 0x00]),
        ];
        with_bus(&expectations, |sensor| {
            assert_eq!(sensor.read_if_ready(), Err(Error::Crc));
        });
    }

    #[test]
    fn temperature_offset_is_encoded_and_clamped() {
        assert_eq!(encode_temperature_offset(4.0), 1498);
        assert_eq!(encode_temperature_offset(-1.0), 0);
        assert_eq!(encode_temperature_offset(500.0), u16::MAX);
    }
}
