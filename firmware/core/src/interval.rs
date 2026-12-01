#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Interval {
    period_ms: u64,
    next_due_ms: u64,
}

impl Interval {
    pub const fn new(period_ms: u64, first_due_ms: u64) -> Self {
        Self {
            period_ms,
            next_due_ms: first_due_ms,
        }
    }

    pub fn restart(&mut self, now_ms: u64) {
        self.next_due_ms = now_ms + self.period_ms;
    }

    pub fn due(&mut self, now_ms: u64) -> bool {
        if now_ms < self.next_due_ms {
            return false;
        }
        self.next_due_ms += self.period_ms;
        if self.next_due_ms <= now_ms {
            self.next_due_ms = now_ms + self.period_ms;
        }
        true
    }

    pub const fn ms_until_due(&self, now_ms: u64) -> u64 {
        self.next_due_ms.saturating_sub(now_ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ms_until_due_counts_down_and_never_goes_negative() {
        let every_second = Interval::new(1_000, 4_000);
        assert_eq!(every_second.ms_until_due(3_250), 750);
        assert_eq!(every_second.ms_until_due(4_000), 0);
        assert_eq!(every_second.ms_until_due(9_000), 0);
    }

    #[test]
    fn fires_once_per_period() {
        let mut every_second = Interval::new(1_000, 0);
        assert!(every_second.due(0));
        assert!(!every_second.due(999));
        assert!(every_second.due(1_000));
        assert!(!every_second.due(1_500));
    }

    #[test]
    fn late_ticks_keep_the_original_grid() {
        let mut every_second = Interval::new(1_000, 0);
        assert!(every_second.due(0));
        assert!(every_second.due(1_020));
        assert!(!every_second.due(1_999));
        assert!(every_second.due(2_000));
    }

    #[test]
    fn long_stall_does_not_cause_catch_up_burst() {
        let mut every_second = Interval::new(1_000, 0);
        assert!(every_second.due(0));
        assert!(every_second.due(10_500));
        assert!(!every_second.due(10_600));
        assert!(every_second.due(11_500));
    }

    #[test]
    fn restart_moves_next_tick_one_period_ahead() {
        let mut every_second = Interval::new(1_000, 0);
        every_second.restart(7_300);
        assert!(!every_second.due(8_299));
        assert!(every_second.due(8_300));
    }
}
