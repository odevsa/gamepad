//! Input report rate (FR-002-11).

use crate::input::Timestamp;

/// Counts distinct report timestamps per 1 s window. Events of the same report
/// share a timestamp, so a diagonal stick move counts once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RateMeter {
    window_start: Option<Timestamp>,
    last: Option<Timestamp>,
    reports: u32,
    rate: Option<u32>,
}

impl RateMeter {
    const WINDOW_US: u64 = 1_000_000;
    /// A window only counts when activity continued until (nearly) its end.
    const MAX_GAP_US: u64 = 100_000;

    /// Records one input event at `at`.
    pub fn record(&mut self, at: Timestamp) {
        if self.last == Some(at) {
            return;
        }
        match self.window_start {
            Some(start) if at.micros_since(start) < Self::WINDOW_US => {}
            Some(start) => {
                let last = self.last.map_or(0, |l| l.0);
                let active_until_end = last + Self::MAX_GAP_US >= start.0 + Self::WINDOW_US;
                let no_idle_gap = at.0.saturating_sub(last) <= Self::MAX_GAP_US;
                if active_until_end && no_idle_gap {
                    self.rate = Some(self.reports);
                }
                self.window_start = Some(at);
                self.reports = 0;
            }
            None => self.window_start = Some(at),
        }
        self.reports += 1;
        self.last = Some(at);
    }

    /// Reports per second of the last complete, continuously active window.
    pub fn rate(&self) -> Option<u32> {
        self.rate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(meter: &mut RateMeter, hz: u64, from_us: u64, seconds: u64) {
        let step = 1_000_000 / hz;
        let mut t = from_us;
        while t < from_us + seconds * 1_000_000 {
            meter.record(Timestamp(t));
            meter.record(Timestamp(t)); // second axis of the same report
            t += step;
        }
    }

    #[test]
    fn measures_steady_rate() {
        // FR-002-11
        let mut m = RateMeter::default();
        assert_eq!(m.rate(), None);
        feed(&mut m, 250, 0, 3);
        assert_eq!(m.rate(), Some(250));
    }

    #[test]
    fn ignores_windows_with_idle_tail() {
        // FR-002-11
        let mut m = RateMeter::default();
        feed(&mut m, 125, 0, 2);
        assert_eq!(m.rate(), Some(125));
        // Burst of 10 reports, then silence, then a new event much later.
        for i in 0..10 {
            m.record(Timestamp(10_000_000 + i * 1000));
        }
        m.record(Timestamp(20_000_000));
        assert_eq!(
            m.rate(),
            Some(125),
            "idle window must not overwrite the rate"
        );
    }
}
