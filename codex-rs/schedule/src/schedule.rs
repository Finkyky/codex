//! Interval arithmetic: how long to wait, and how many times a loop may fire.

use std::fmt;

/// Why an interval could not be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleError {
    /// An interval of zero would fire forever without waiting.
    Zero,
    /// The interval is longer than a session can reasonably wait.
    TooLong,
}

impl fmt::Display for ScheduleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Zero => f.write_str("an interval must be longer than zero"),
            Self::TooLong => f.write_str("the interval is longer than a session can wait"),
        }
    }
}

impl std::error::Error for ScheduleError {}

/// The longest a loop may wait between fires: twenty-four hours.
///
/// A loop lives only as long as the session, so an interval longer than a day cannot fire twice in
/// any session that would still be open. Refusing it is clearer than accepting a loop that will never
/// run.
pub const MAX_INTERVAL_SECONDS: u64 = 24 * 60 * 60;

/// How often a loop fires.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Interval {
    seconds: u64,
}

impl Interval {
    /// Build an interval from a count of seconds.
    pub fn from_seconds(seconds: u64) -> Result<Self, ScheduleError> {
        if seconds == 0 {
            return Err(ScheduleError::Zero);
        }
        if seconds > MAX_INTERVAL_SECONDS {
            return Err(ScheduleError::TooLong);
        }
        Ok(Self { seconds })
    }

    /// Build an interval from minutes, for the common case.
    pub fn from_minutes(minutes: u64) -> Result<Self, ScheduleError> {
        let seconds = minutes.saturating_mul(60);
        Self::from_seconds(seconds)
    }

    /// The interval in seconds.
    pub fn seconds(self) -> u64 {
        self.seconds
    }

    /// The interval in minutes, rounded down, for a message.
    pub fn minutes(self) -> u64 {
        self.seconds / 60
    }

    /// A short label for a message, such as `5m` or `90s`.
    pub fn label(self) -> String {
        if self.seconds % 60 == 0 {
            format!("{}m", self.seconds / 60)
        } else {
            format!("{}s", self.seconds)
        }
    }
}
