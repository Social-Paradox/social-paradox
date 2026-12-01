//! Sensor health state machine: when to (re)initialise the sensor, when a running
//! sensor counts as failed, and which status flags the current state implies.
//!
//! It only decides; the device code performs the I2C work and reports back.

use crate::Flags;

#[derive(Debug, Clone, Copy)]
pub struct SupervisorConfig {
    /// Readings during this period after a (re)start are flagged as warming up.
    pub warmup_ms: u64,
    /// A running sensor that delivered nothing for this long counts as one failure.
    pub stale_after_ms: u64,
    /// Consecutive failures that trigger a full re-initialisation.
    pub max_failures: u32,
    /// Delay before retrying a failed initialisation.
    pub init_retry_ms: u64,
}

/// What the device loop should do next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Run the full init sequence (stop, reinit, configure, start periodic measurement).
    Init,
    /// Sensor is running: check data-ready and read if available.
    Poll,
    /// Nothing to do yet (waiting for an init retry).
    Wait,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Down { retry_at_ms: u64 },
    Up { started_at_ms: u64, last_ok_ms: u64 },
}

#[derive(Debug, Clone)]
pub struct SensorSupervisor {
    cfg: SupervisorConfig,
    state: State,
    failures: u32,
}

impl SensorSupervisor {
    pub fn new(cfg: SupervisorConfig) -> Self {
        Self {
            cfg,
            state: State::Down { retry_at_ms: 0 },
            failures: 0,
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
            last_ok_ms: now_ms,
        };
        self.failures = 0;
    }

    pub fn init_failed(&mut self, now_ms: u64) {
        self.state = State::Down {
            retry_at_ms: now_ms + self.cfg.init_retry_ms,
        };
    }

    /// A reading arrived. Also counts as "alive" for staleness.
    pub fn read_succeeded(&mut self, now_ms: u64) {
        if let State::Up { last_ok_ms, .. } = &mut self.state {
            *last_ok_ms = now_ms;
        }
        self.failures = 0;
    }

    /// A data-ready check or a read failed on the bus.
    pub fn read_failed(&mut self, now_ms: u64) {
        self.register_failure(now_ms);
    }

    /// Call on every poll while no new data is ready. Turns a silent sensor into failures.
    pub fn no_data(&mut self, now_ms: u64) {
        if let State::Up { last_ok_ms, .. } = self.state {
            if now_ms.saturating_sub(last_ok_ms) >= self.cfg.stale_after_ms {
                // Restart the stale window so a silent sensor fails once per window, not per poll.
                if let State::Up { last_ok_ms, .. } = &mut self.state {
                    *last_ok_ms = now_ms;
                }
                self.register_failure(now_ms);
            }
        }
    }

    pub fn flags(&self, now_ms: u64) -> Flags {
        let (warming, error) = match self.state {
            State::Down { .. } => (false, true),
            State::Up { started_at_ms, .. } => (
                now_ms.saturating_sub(started_at_ms) < self.cfg.warmup_ms,
                self.failures > 0,
            ),
        };
        Flags::empty()
            .with(Flags::WARMING_UP, warming)
            .with(Flags::SENSOR_ERROR, error)
    }

    pub fn is_up(&self) -> bool {
        matches!(self.state, State::Up { .. })
    }

    fn register_failure(&mut self, now_ms: u64) {
        self.failures += 1;
        if self.failures >= self.cfg.max_failures {
            // Re-initialise right away; init_failed() schedules later retries.
            self.state = State::Down {
                retry_at_ms: now_ms,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CFG: SupervisorConfig = SupervisorConfig {
        warmup_ms: 180_000,
        stale_after_ms: 15_000,
        max_failures: 3,
        init_retry_ms: 10_000,
    };

    fn started_at(t: u64) -> SensorSupervisor {
        let mut s = SensorSupervisor::new(CFG);
        assert_eq!(s.next_step(0), Step::Init);
        s.init_succeeded(t);
        s
    }

    #[test]
    fn failed_init_waits_for_retry_delay() {
        let mut s = SensorSupervisor::new(CFG);
        s.init_failed(1_000);
        assert_eq!(s.next_step(10_999), Step::Wait);
        assert_eq!(s.next_step(11_000), Step::Init);
        assert!(s.flags(5_000).contains(Flags::SENSOR_ERROR));
    }

    #[test]
    fn warmup_flag_clears_after_warmup_period() {
        let s = started_at(2_000);
        assert!(s.flags(2_000 + 179_999).contains(Flags::WARMING_UP));
        assert!(!s.flags(2_000 + 180_000).contains(Flags::WARMING_UP));
    }

    #[test]
    fn third_consecutive_failure_triggers_reinit() {
        let mut s = started_at(0);
        s.read_failed(5_000);
        s.read_failed(6_000);
        assert_eq!(s.next_step(6_000), Step::Poll);
        assert!(s.flags(6_000).contains(Flags::SENSOR_ERROR));
        s.read_failed(7_000);
        assert_eq!(s.next_step(7_000), Step::Init);
    }

    #[test]
    fn success_resets_failure_count() {
        let mut s = started_at(0);
        s.read_failed(1_000);
        s.read_failed(2_000);
        s.read_succeeded(3_000);
        assert!(!s.flags(3_000).contains(Flags::SENSOR_ERROR));
        s.read_failed(4_000);
        s.read_failed(5_000);
        assert_eq!(s.next_step(5_000), Step::Poll);
    }

    #[test]
    fn silent_sensor_fails_once_per_stale_window() {
        let mut s = started_at(0);
        // Polled every second without data: no failure before the stale window ends.
        for t in (1_000..15_000).step_by(1_000) {
            s.no_data(t);
        }
        assert!(!s.flags(14_000).contains(Flags::SENSOR_ERROR));
        s.no_data(15_000);
        assert!(s.flags(15_000).contains(Flags::SENSOR_ERROR));
        assert_eq!(s.next_step(15_000), Step::Poll);
        // Two more silent windows -> third failure -> re-init.
        for t in (16_000..=45_000).step_by(1_000) {
            s.no_data(t);
        }
        assert_eq!(s.next_step(45_000), Step::Init);
    }

    #[test]
    fn reinit_restarts_warmup() {
        let mut s = started_at(0);
        for t in [1_000, 2_000, 3_000] {
            s.read_failed(t);
        }
        s.init_succeeded(400_000);
        assert!(s.flags(400_001).contains(Flags::WARMING_UP));
        assert!(!s.flags(400_001).contains(Flags::SENSOR_ERROR));
    }
}
