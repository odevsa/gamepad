//! Ring buffer of discrete input events (FR-002-12).

use crate::device::DeviceId;
use crate::input::{Button, Timestamp};
use std::collections::VecDeque;

/// What happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogKind {
    /// Device connected (name).
    Connected(String),
    /// Device disconnected (name).
    Disconnected(String),
    /// Button pressed.
    Pressed(Button),
    /// Button released.
    Released(Button),
    /// Raw button pressed, by number (FR-002-16).
    RawPressed(usize),
    /// Raw button released, by number (FR-002-16).
    RawReleased(usize),
}

/// One log entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    /// When.
    pub at: Timestamp,
    /// Which device.
    pub device: DeviceId,
    /// What.
    pub kind: LogKind,
}

/// Bounded log, newest first. Allocates once; never grows past [`EventLog::CAPACITY`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventLog {
    entries: VecDeque<LogEntry>,
}

impl Default for EventLog {
    fn default() -> Self {
        Self {
            entries: VecDeque::with_capacity(Self::CAPACITY),
        }
    }
}

impl EventLog {
    /// Maximum number of entries kept.
    pub const CAPACITY: usize = 200;

    /// Adds an entry, evicting the oldest when full.
    pub fn push(&mut self, entry: LogEntry) {
        if self.entries.len() == Self::CAPACITY {
            self.entries.pop_back();
        }
        self.entries.push_front(entry);
    }

    /// Entries, newest first.
    pub fn iter(&self) -> impl Iterator<Item = &LogEntry> {
        self.entries.iter()
    }

    /// Entries of one device, newest first.
    pub fn for_device(&self, device: DeviceId) -> impl Iterator<Item = &LogEntry> {
        self.entries.iter().filter(move |e| e.device == device)
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the log is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(i: u64) -> LogEntry {
        LogEntry {
            at: Timestamp(i),
            device: DeviceId(0),
            kind: LogKind::Pressed(Button::South),
        }
    }

    #[test]
    fn keeps_newest_first_and_caps() {
        // FR-002-12
        let mut log = EventLog::default();
        for i in 0..250 {
            log.push(entry(i));
        }
        assert_eq!(log.len(), EventLog::CAPACITY);
        assert_eq!(log.iter().next().map(|e| e.at), Some(Timestamp(249)));
        assert_eq!(log.iter().last().map(|e| e.at), Some(Timestamp(50)));
    }

    #[test]
    fn filters_by_device() {
        // FR-002-12
        let mut log = EventLog::default();
        log.push(entry(1));
        log.push(LogEntry {
            device: DeviceId(7),
            ..entry(2)
        });
        assert_eq!(log.for_device(DeviceId(7)).count(), 1);
    }
}
