use crate::Flags;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SupervisorConfig {
    pub warmup_ms: u64,
    pub silence_limit_ms: u64,
    pub max_consecutive_failures: u32,
    pub init_retry_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Init,
    Poll,
    Wait,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoData {
    Tolerated,
    SensorSilent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Down {
        retry_at_ms: u64,
    },
    Up {
        started_at_ms: u64,
        last_reading_ms: u64,
    },
}

#[derive(Debug, Clone)]
pub struct SensorSupervisor {
    config: SupervisorConfig,
    state: State,
    consecutive_failures: u32,
}

impl SensorSupervisor {
    pub const fn new(config: SupervisorConfig) -> Self {
        Self {
            config,
            state: State::Down { retry_at_ms: 0 },
            consecutive_failures: 0,
        }
    }

    pub fn next_step(&self, now_ms: u64) -> Step {
        match self.state {
            State::Down { retry_at_ms } if now_ms >= retry_at_ms => Step::Init,
            State::Down { .. } => Step::Wait,
            State::Up { .. } => Step::Poll,
        }
    }

    pub fn init_succeeded(&mut self, now_ms: u64) {
        self.state = State::Up {
            started_at_ms: now_ms,
            last_reading_ms: now_ms,
        };
        self.consecutive_failures = 0;
    }

    pub fn init_failed(&mut self, now_ms: u64) {
        self.schedule_init(now_ms + self.config.init_retry_ms);
    }

    pub fn read_succeeded(&mut self, now_ms: u64) {
        if let State::Up {
            last_reading_ms, ..
        } = &mut self.state
        {
            *last_reading_ms = now_ms;
        }
        self.consecutive_failures = 0;
    }

    pub fn read_failed(&mut self, now_ms: u64) {
        self.consecutive_failures += 1;
        if self.consecutive_failures >= self.config.max_consecutive_failures {
            self.schedule_init(now_ms);
        }
    }

    pub fn no_data(&mut self, now_ms: u64) -> NoData {
        match self.state {
            State::Up {
                last_reading_ms, ..
            } if now_ms.saturating_sub(last_reading_ms) >= self.config.silence_limit_ms => {
                self.schedule_init(now_ms);
                NoData::SensorSilent
            }
            _ => NoData::Tolerated,
        }
    }

    pub fn flags(&self, now_ms: u64) -> Flags {
        let (warming_up, sensor_error) = match self.state {
            State::Down { .. } => (false, true),
            State::Up { started_at_ms, .. } => (
                now_ms.saturating_sub(started_at_ms) < self.config.warmup_ms,
                self.consecutive_failures > 0,
            ),
        };
        Flags::empty()
            .with(Flags::WARMING_UP, warming_up)
            .with(Flags::SENSOR_ERROR, sensor_error)
    }

    pub const fn ms_until_retry(&self, now_ms: u64) -> u64 {
        match self.state {
            State::Down { retry_at_ms } => retry_at_ms.saturating_sub(now_ms),
            State::Up { .. } => 0,
        }
    }

    fn schedule_init(&mut self, at_ms: u64) {
        self.state = State::Down { retry_at_ms: at_ms };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: SupervisorConfig = SupervisorConfig {
        warmup_ms: 180_000,
        silence_limit_ms: 15_000,
        max_consecutive_failures: 3,
        init_retry_ms: 10_000,
    };

    fn started_at(now_ms: u64) -> SensorSupervisor {
        let mut supervisor = SensorSupervisor::new(CONFIG);
        assert_eq!(supervisor.next_step(0), Step::Init);
        supervisor.init_succeeded(now_ms);
        supervisor
    }

    #[test]
    fn failed_init_waits_for_retry_delay_and_reports_error() {
        let mut supervisor = SensorSupervisor::new(CONFIG);
        supervisor.init_failed(1_000);
        assert_eq!(supervisor.next_step(10_999), Step::Wait);
        assert_eq!(supervisor.next_step(11_000), Step::Init);
        assert!(supervisor.flags(5_000).contains(Flags::SENSOR_ERROR));
        assert_eq!(supervisor.ms_until_retry(4_000), 7_000);
        assert_eq!(supervisor.ms_until_retry(12_000), 0);
    }

    #[test]
    fn warmup_flag_clears_after_warmup_period() {
        let supervisor = started_at(2_000);
        assert!(supervisor.flags(181_999).contains(Flags::WARMING_UP));
        assert!(!supervisor.flags(182_000).contains(Flags::WARMING_UP));
    }

    #[test]
    fn third_consecutive_read_failure_triggers_reinit() {
        let mut supervisor = started_at(0);
        supervisor.read_failed(5_000);
        supervisor.read_failed(6_000);
        assert_eq!(supervisor.next_step(6_000), Step::Poll);
        assert!(supervisor.flags(6_000).contains(Flags::SENSOR_ERROR));
        supervisor.read_failed(7_000);
        assert_eq!(supervisor.next_step(7_000), Step::Init);
    }

    #[test]
    fn successful_read_resets_failure_count() {
        let mut supervisor = started_at(0);
        supervisor.read_failed(1_000);
        supervisor.read_failed(2_000);
        supervisor.read_succeeded(3_000);
        assert!(!supervisor.flags(3_000).contains(Flags::SENSOR_ERROR));
        supervisor.read_failed(4_000);
        supervisor.read_failed(5_000);
        assert_eq!(supervisor.next_step(5_000), Step::Poll);
    }

    #[test]
    fn silence_shorter_than_limit_is_tolerated() {
        let mut supervisor = started_at(0);
        for now in (1_000..15_000).step_by(1_000) {
            assert_eq!(supervisor.no_data(now), NoData::Tolerated);
        }
        assert_eq!(supervisor.next_step(14_000), Step::Poll);
        assert!(!supervisor.flags(14_000).contains(Flags::SENSOR_ERROR));
    }

    #[test]
    fn silence_reaching_limit_reports_error_and_reinitialises_at_once() {
        let mut supervisor = started_at(0);
        supervisor.read_succeeded(5_000);
        assert_eq!(supervisor.no_data(19_999), NoData::Tolerated);
        assert_eq!(supervisor.no_data(20_000), NoData::SensorSilent);
        assert_eq!(supervisor.next_step(20_000), Step::Init);
        assert!(supervisor.flags(20_000).contains(Flags::SENSOR_ERROR));
    }

    #[test]
    fn no_data_while_down_is_tolerated() {
        let mut supervisor = SensorSupervisor::new(CONFIG);
        supervisor.init_failed(0);
        assert_eq!(supervisor.no_data(60_000), NoData::Tolerated);
    }

    #[test]
    fn reinit_restarts_warmup_and_clears_error() {
        let mut supervisor = started_at(0);
        for now in [1_000, 2_000, 3_000] {
            supervisor.read_failed(now);
        }
        supervisor.init_succeeded(400_000);
        let flags = supervisor.flags(400_001);
        assert!(flags.contains(Flags::WARMING_UP));
        assert!(!flags.contains(Flags::SENSOR_ERROR));
    }
}
