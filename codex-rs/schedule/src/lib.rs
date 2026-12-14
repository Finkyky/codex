//! Repeats a prompt on a timer for as long as the session is open.
//!
//! Some work is a loop: poll a build, watch a log, re-run the tests until they pass. Typing the same
//! prompt again every few minutes is the wrong interface for that.
//!
//! This crate holds the schedule and answers one question: when does this loop fire next? It performs
//! no I/O and owns no timer: a caller asks for the next instant, sleeps until then, and reports back.
//! That keeps the arithmetic testable and lets a caller drive it from whatever clock it already has.
//!
//! ## What a loop is
//!
//! A loop is a prompt, an interval, and a count of how many times it has fired. It lives only as long
//! as the session: nothing is written to disk, and a restart does not bring it back. That is the point
//! of a loop rather than a scheduled task.

mod loop_state;
mod schedule;

pub use loop_state::Loop;
pub use loop_state::LoopId;
pub use loop_state::Loops;
pub use schedule::Interval;
pub use schedule::ScheduleError;

use std::fmt;

/// Why a loop could not be created or advanced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoopError {
    /// The interval is zero or otherwise unusable.
    BadInterval(ScheduleError),
    /// A loop with this id does not exist.
    UnknownLoop { id: LoopId },
    /// The loop already ended, so it cannot fire again.
    Ended { id: LoopId },
    /// The loop has fired as many times as it was allowed to.
    Exhausted { id: LoopId },
}

impl fmt::Display for LoopError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadInterval(error) => write!(f, "{error}"),
            Self::UnknownLoop { id } => write!(f, "no loop with id {}", id.0),
            Self::Ended { id } => write!(f, "loop {} already ended", id.0),
            Self::Exhausted { id } => write!(f, "loop {} has fired its last time", id.0),
        }
    }
}

impl std::error::Error for LoopError {}

impl From<ScheduleError> for LoopError {
    fn from(error: ScheduleError) -> Self {
        Self::BadInterval(error)
    }
}

#[cfg(test)]
mod tests;
