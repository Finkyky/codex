//! A loop's state, and the set of loops a session holds.

use crate::Interval;
use crate::LoopError;
use std::collections::BTreeMap;

/// Identifies a loop within a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LoopId(pub u64);

/// One prompt that repeats on a timer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loop {
    id: LoopId,
    /// What to send each time.
    prompt: String,
    /// How long to wait between fires.
    interval: Interval,
    /// How many times it has fired.
    fired: u64,
    /// The most times it may fire, or `None` for as long as the session is open.
    max_fires: Option<u64>,
    /// Whether it was stopped before reaching its limit.
    stopped: bool,
}

impl Loop {
    /// The loop's id.
    pub fn id(&self) -> LoopId {
        self.id
    }

    /// What to send each time.
    pub fn prompt(&self) -> &str {
        &self.prompt
    }

    /// How often it fires.
    pub fn interval(&self) -> Interval {
        self.interval
    }

    /// How many times it has fired.
    pub fn fired(&self) -> u64 {
        self.fired
    }

    /// The most times it may fire, or `None` for an open-ended loop.
    pub fn max_fires(&self) -> Option<u64> {
        self.max_fires
    }

    /// Whether the loop has ended, either by reaching its limit or by being stopped.
    pub fn is_ended(&self) -> bool {
        self.stopped || self.max_fires.is_some_and(|max| self.fired >= max)
    }

    /// Whether the loop may fire again.
    pub fn can_fire(&self) -> bool {
        !self.is_ended()
    }

    /// How many fires are left, or `None` for an open-ended loop.
    pub fn remaining(&self) -> Option<u64> {
        self.max_fires.map(|max| max.saturating_sub(self.fired))
    }

    /// Record one fire.
    pub(crate) fn fire(&mut self) -> Result<(), LoopError> {
        if self.stopped {
            return Err(LoopError::Ended { id: self.id });
        }
        if self.max_fires.is_some_and(|max| self.fired >= max) {
            return Err(LoopError::Exhausted { id: self.id });
        }
        self.fired += 1;
        Ok(())
    }

    /// Stop the loop, so it does not fire again.
    pub(crate) fn stop(&mut self) {
        self.stopped = true;
    }
}

/// Every loop a session holds.
///
/// A loop is removed from the set only when a caller asks for it to be forgotten; an ended loop stays
/// so a person can still see what ran.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Loops {
    next_id: u64,
    loops: BTreeMap<LoopId, Loop>,
}

impl Loops {
    pub fn new() -> Self {
        Self::default()
    }

    /// Start a loop, returning its id.
    ///
    /// `max_fires` of `None` means the loop runs for as long as the session is open. A `Some(0)` is
    /// refused, because a loop that may never fire is a mistake rather than a schedule.
    pub fn start(
        &mut self,
        prompt: impl Into<String>,
        interval: Interval,
        max_fires: Option<u64>,
    ) -> Result<LoopId, LoopError> {
        if max_fires == Some(0) {
            return Err(LoopError::Exhausted {
                id: LoopId(self.next_id),
            });
        }
        let id = LoopId(self.next_id);
        self.next_id += 1;
        self.loops.insert(
            id,
            Loop {
                id,
                prompt: prompt.into(),
                interval,
                fired: 0,
                max_fires,
                stopped: false,
            },
        );
        Ok(id)
    }

    /// The loop with this id.
    pub fn get(&self, id: LoopId) -> Option<&Loop> {
        self.loops.get(&id)
    }

    /// Every loop, in the order they were started.
    pub fn all(&self) -> Vec<&Loop> {
        self.loops.values().collect()
    }

    /// The loops that may still fire, in the order they were started.
    pub fn active(&self) -> Vec<&Loop> {
        self.loops.values().filter(|item| item.can_fire()).collect()
    }

    /// How many loops the session holds, ended or not.
    pub fn len(&self) -> usize {
        self.loops.len()
    }

    /// Whether the session holds no loops.
    pub fn is_empty(&self) -> bool {
        self.loops.is_empty()
    }

    /// Record that a loop fired.
    pub fn fire(&mut self, id: LoopId) -> Result<(), LoopError> {
        let item = self
            .loops
            .get_mut(&id)
            .ok_or(LoopError::UnknownLoop { id })?;
        item.fire()
    }

    /// Stop a loop, so it does not fire again.
    pub fn stop(&mut self, id: LoopId) -> Result<(), LoopError> {
        let item = self
            .loops
            .get_mut(&id)
            .ok_or(LoopError::UnknownLoop { id })?;
        item.stop();
        Ok(())
    }

    /// Stop every loop, for a session that is closing.
    pub fn stop_all(&mut self) {
        for item in self.loops.values_mut() {
            item.stop();
        }
    }

    /// Forget a loop entirely.
    pub fn remove(&mut self, id: LoopId) -> Result<(), LoopError> {
        self.loops
            .remove(&id)
            .map(|_| ())
            .ok_or(LoopError::UnknownLoop { id })
    }
}
