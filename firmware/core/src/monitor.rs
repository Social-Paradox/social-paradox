use core::fmt::Debug;

use crate::{Interval, NoData, Reading, Sample, SensorSupervisor, Step, SupervisorConfig};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeasurementMode {
    Periodic,
    SingleShot,
}

pub trait Co2Sensor {
    type Error: Debug;

    fn start(&mut self, mode: MeasurementMode) -> Result<u64, Self::Error>;
    fn read_if_ready(&mut self) -> Result<Option<Reading>, Self::Error>;
    fn trigger_single_shot(&mut self) -> Result<(), Self::Error>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonitorConfig {
    pub mode: MeasurementMode,
    pub poll_interval_ms: u64,
    pub supervisor: SupervisorConfig,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Report {
    Measured(Reading),
    Failed,
}

#[derive(Debug, Clone)]
pub struct Monitor {
    mode: MeasurementMode,
    supervisor: SensorSupervisor,
    poll: Interval,
}

impl Monitor {
    pub const fn new(config: MonitorConfig) -> Self {
        Self {
            mode: config.mode,
            supervisor: SensorSupervisor::new(config.supervisor),
            poll: Interval::new(config.poll_interval_ms, 0),
        }
    }

    pub fn tick<S: Co2Sensor>(&mut self, sensor: &mut S, now_ms: u64) -> Option<Sample> {
        let report = match self.supervisor.next_step(now_ms) {
            Step::Init => self.start(sensor, now_ms)?,
            Step::Poll if self.poll.due(now_ms) => self.poll(sensor, now_ms)?,
            Step::Poll | Step::Wait => return None,
        };
        Some(Sample {
            ms_since_boot: now_ms,
            reading: match report {
                Report::Measured(reading) => Some(reading),
                Report::Failed => None,
            },
            flags: self.supervisor.flags(now_ms),
        })
    }

    pub fn ms_until_next_tick(&self, now_ms: u64) -> u64 {
        match self.supervisor.next_step(now_ms) {
            Step::Init => 0,
            Step::Wait => self.supervisor.ms_until_retry(now_ms),
            Step::Poll => self.poll.ms_until_due(now_ms),
        }
    }

    fn start<S: Co2Sensor>(&mut self, sensor: &mut S, now_ms: u64) -> Option<Report> {
        match sensor.start(self.mode) {
            Ok(serial) => {
                log::info!("SCD41 {serial:#014x} started in {:?} mode", self.mode);
                self.supervisor.init_succeeded(now_ms);
                self.poll.restart(now_ms);
                None
            }
            Err(error) => {
                log::error!("SCD41 start failed: {error:?}");
                self.supervisor.init_failed(now_ms);
                Some(Report::Failed)
            }
        }
    }

    fn poll<S: Co2Sensor>(&mut self, sensor: &mut S, now_ms: u64) -> Option<Report> {
        match sensor.read_if_ready() {
            Ok(Some(reading)) => {
                self.supervisor.read_succeeded(now_ms);
                if self.mode == MeasurementMode::SingleShot {
                    if let Err(error) = sensor.trigger_single_shot() {
                        log::warn!("SCD41 next single-shot trigger failed: {error:?}");
                    }
                }
                Some(Report::Measured(reading))
            }
            Ok(None) => match self.supervisor.no_data(now_ms) {
                NoData::Tolerated => None,
                NoData::SensorSilent => {
                    log::warn!("SCD41 silent, restarting");
                    Some(Report::Failed)
                }
            },
            Err(error) => {
                log::warn!("SCD41 read failed: {error:?}");
                self.supervisor.read_failed(now_ms);
                Some(Report::Failed)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Flags;
    use std::collections::VecDeque;

    const CONFIG: MonitorConfig = MonitorConfig {
        mode: MeasurementMode::Periodic,
        poll_interval_ms: 1_000,
        supervisor: SupervisorConfig {
            warmup_ms: 180_000,
            silence_limit_ms: 15_000,
            max_consecutive_failures: 3,
            init_retry_ms: 10_000,
        },
    };

    const READING: Reading = Reading {
        co2_ppm: 812,
        temp_c: 22.5,
        rh_pct: 41.0,
    };

    #[derive(Default)]
    struct FakeSensor {
        starts: VecDeque<Result<u64, &'static str>>,
        reads: VecDeque<Result<Option<Reading>, &'static str>>,
        trigger_result: Option<&'static str>,
        started_modes: Vec<MeasurementMode>,
        triggers: usize,
    }

    impl Co2Sensor for FakeSensor {
        type Error = &'static str;

        fn start(&mut self, mode: MeasurementMode) -> Result<u64, Self::Error> {
            self.started_modes.push(mode);
            self.starts.pop_front().unwrap_or(Ok(1))
        }

        fn read_if_ready(&mut self) -> Result<Option<Reading>, Self::Error> {
            self.reads.pop_front().unwrap_or(Ok(None))
        }

        fn trigger_single_shot(&mut self) -> Result<(), Self::Error> {
            self.triggers += 1;
            self.trigger_result.map_or(Ok(()), Err)
        }
    }

    fn started(config: MonitorConfig, sensor: &mut FakeSensor) -> Monitor {
        let mut monitor = Monitor::new(config);
        assert_eq!(monitor.tick(sensor, 0), None);
        monitor
    }

    #[test]
    fn first_tick_starts_sensor_in_configured_mode() {
        let mut sensor = FakeSensor::default();
        started(CONFIG, &mut sensor);
        assert_eq!(sensor.started_modes, [MeasurementMode::Periodic]);
    }

    #[test]
    fn ready_reading_becomes_sample_with_warmup_flag() {
        let mut sensor = FakeSensor {
            reads: VecDeque::from([Ok(Some(READING))]),
            ..FakeSensor::default()
        };
        let mut monitor = started(CONFIG, &mut sensor);
        assert_eq!(monitor.tick(&mut sensor, 999), None);
        let sample = monitor.tick(&mut sensor, 1_000).unwrap();
        assert_eq!(sample.reading, Some(READING));
        assert_eq!(sample.ms_since_boot, 1_000);
        assert_eq!(sample.flags, Flags::WARMING_UP);
    }

    #[test]
    fn failed_start_reports_error_and_retries_later() {
        let mut sensor = FakeSensor {
            starts: VecDeque::from([Err("nack"), Ok(7)]),
            ..FakeSensor::default()
        };
        let mut monitor = Monitor::new(CONFIG);
        let sample = monitor.tick(&mut sensor, 0).unwrap();
        assert_eq!(sample.reading, None);
        assert!(sample.flags.contains(Flags::SENSOR_ERROR));
        assert_eq!(monitor.ms_until_next_tick(4_000), 6_000);
        assert_eq!(monitor.tick(&mut sensor, 9_999), None);
        assert_eq!(monitor.tick(&mut sensor, 10_000), None);
        assert_eq!(sensor.started_modes.len(), 2);
    }

    #[test]
    fn read_error_reports_error_sample() {
        let mut sensor = FakeSensor {
            reads: VecDeque::from([Err("bus")]),
            ..FakeSensor::default()
        };
        let mut monitor = started(CONFIG, &mut sensor);
        let sample = monitor.tick(&mut sensor, 1_000).unwrap();
        assert_eq!(sample.reading, None);
        assert!(sample.flags.contains(Flags::SENSOR_ERROR));
    }

    #[test]
    fn silent_sensor_reports_error_once_and_restarts() {
        let mut sensor = FakeSensor::default();
        let mut monitor = started(CONFIG, &mut sensor);
        let samples: Vec<Sample> = (1..=15)
            .filter_map(|second| monitor.tick(&mut sensor, second * 1_000))
            .collect();
        assert_eq!(samples.len(), 1);
        assert_eq!(samples[0].ms_since_boot, 15_000);
        assert_eq!(samples[0].reading, None);
        assert_eq!(monitor.ms_until_next_tick(15_000), 0);
        monitor.tick(&mut sensor, 15_000);
        assert_eq!(sensor.started_modes.len(), 2);
    }

    #[test]
    fn single_shot_triggers_next_measurement_after_each_reading() {
        let config = MonitorConfig {
            mode: MeasurementMode::SingleShot,
            ..CONFIG
        };
        let mut sensor = FakeSensor {
            reads: VecDeque::from([Ok(Some(READING)), Ok(None)]),
            ..FakeSensor::default()
        };
        let mut monitor = started(config, &mut sensor);
        monitor.tick(&mut sensor, 1_000);
        monitor.tick(&mut sensor, 2_000);
        assert_eq!(sensor.triggers, 1);
    }

    #[test]
    fn failed_single_shot_trigger_keeps_the_reading() {
        let config = MonitorConfig {
            mode: MeasurementMode::SingleShot,
            ..CONFIG
        };
        let mut sensor = FakeSensor {
            reads: VecDeque::from([Ok(Some(READING))]),
            trigger_result: Some("nack"),
            ..FakeSensor::default()
        };
        let mut monitor = started(config, &mut sensor);
        let sample = monitor.tick(&mut sensor, 1_000).unwrap();
        assert_eq!(sample.reading, Some(READING));
        assert!(!sample.flags.contains(Flags::SENSOR_ERROR));
    }

    #[test]
    fn periodic_mode_never_triggers_single_shots() {
        let mut sensor = FakeSensor {
            reads: VecDeque::from([Ok(Some(READING))]),
            ..FakeSensor::default()
        };
        let mut monitor = started(CONFIG, &mut sensor);
        monitor.tick(&mut sensor, 1_000);
        assert_eq!(sensor.triggers, 0);
    }

    #[test]
    fn sleeps_until_next_poll_while_running() {
        let mut sensor = FakeSensor::default();
        let monitor = started(CONFIG, &mut sensor);
        assert_eq!(monitor.ms_until_next_tick(250), 750);
    }
}
