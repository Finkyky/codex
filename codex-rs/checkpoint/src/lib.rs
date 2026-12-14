//! Records what a turn changed on disk, so the change can be undone.
//!
//! A turn edits files. When the result is wrong, the person wants to go back to how the tree looked
//! before it started, without losing the work of later turns and without a `git` command that also
//! touches changes the turn never made.
//!
//! This crate keeps that record. Before a tool writes a file, the caller hands the path and its
//! current contents to [`Checkpoint::capture`]; afterwards [`Checkpoint::restore`] puts the tree back
//! the way it was.
//!
//! It performs no I/O of its own beyond what the caller asks for: a snapshot is a value the caller
//! holds, so a caller can keep it in memory, write it to disk, or drop it.
//!
//! ## What is deliberately not captured
//!
//! A file that did not exist before the turn is recorded as absent, so a restore deletes it. That is
//! the difference between "undo the turn" and "revert the diff": a file the turn created is part of
//! the turn.
//!
//! A path outside the workspace is refused rather than captured, because a restore that reaches
//! outside the tree the person approved is worse than a failed undo.

mod path;
mod snapshot;

pub use path::Scope;
pub use snapshot::Entry;
pub use snapshot::Snapshot;

use std::collections::BTreeMap;
use std::fmt;

/// Why a capture or a restore could not be done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckpointError {
    /// The path is outside the workspace the caller declared.
    OutsideScope { path: String },
    /// The path could not be read, with the reason.
    Unreadable { path: String, reason: String },
    /// The path could not be written back, with the reason.
    Unwritable { path: String, reason: String },
    /// A restore was asked for a snapshot that holds no entry for this path.
    NotCaptured { path: String },
}

impl fmt::Display for CheckpointError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutsideScope { path } => {
                write!(f, "{path} is outside the workspace")
            }
            Self::Unreadable { path, reason } => {
                write!(f, "could not read {path}: {reason}")
            }
            Self::Unwritable { path, reason } => {
                write!(f, "could not write {path}: {reason}")
            }
            Self::NotCaptured { path } => {
                write!(f, "{path} was not captured before this turn")
            }
        }
    }
}

impl std::error::Error for CheckpointError {}

/// The files one turn touched, and what they held before it.
///
/// A path is captured once. A second capture of the same path is ignored, because the first one is
/// the state before the turn and a later one would be the state after an edit.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Checkpoint {
    entries: BTreeMap<String, Entry>,
}

impl Checkpoint {
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether this turn touched nothing.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// How many paths this turn touched.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Capture a path's current state, unless it is already captured.
    ///
    /// `content` is what the file holds now, or `None` when it does not exist. A caller that reads
    /// the file itself passes the bytes; a caller that only knows the path can use
    /// [`Checkpoint::capture_from_disk`].
    pub fn capture(
        &mut self,
        scope: &Scope,
        path: &str,
        content: Option<Vec<u8>>,
    ) -> Result<(), CheckpointError> {
        let key = scope.check(path)?;
        self.entries.entry(key).or_insert_with(|| match content {
            Some(bytes) => Entry::Present(bytes),
            None => Entry::Absent,
        });
        Ok(())
    }

    /// Capture a path by reading it, treating a missing file as absent.
    pub fn capture_from_disk(&mut self, scope: &Scope, path: &str) -> Result<(), CheckpointError> {
        let key = scope.check(path)?;
        if self.entries.contains_key(&key) {
            return Ok(());
        }
        let entry = match std::fs::read(&key) {
            Ok(bytes) => Entry::Present(bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Entry::Absent,
            Err(error) => {
                return Err(CheckpointError::Unreadable {
                    path: key,
                    reason: error.to_string(),
                });
            }
        };
        self.entries.insert(key, entry);
        Ok(())
    }

    /// A snapshot of what this turn touched, for a restore that can be retried or inspected.
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            entries: self.entries.clone(),
        }
    }

    /// Put every captured path back the way it was.
    ///
    /// Returns the paths that were restored and the paths that could not be, so a caller can tell a
    /// person exactly what happened rather than reporting a bare failure. A path that could not be
    /// restored is left as it is: a partial restore is reported, never hidden.
    pub fn restore(&self, scope: &Scope) -> Restored {
        let mut restored = Vec::new();
        let mut failed = Vec::new();
        for (path, entry) in &self.entries {
            if scope.check(path).is_err() {
                failed.push(CheckpointError::OutsideScope { path: path.clone() });
                continue;
            }
            match entry.restore(path) {
                Ok(()) => restored.push(path.clone()),
                Err(error) => failed.push(error),
            }
        }
        Restored { restored, failed }
    }
}

/// The outcome of a restore.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Restored {
    /// Paths put back the way they were.
    pub restored: Vec<String>,
    /// Paths that could not be put back, with the reason.
    pub failed: Vec<CheckpointError>,
}

impl Restored {
    /// Whether every captured path was put back.
    pub fn is_complete(&self) -> bool {
        self.failed.is_empty()
    }
}

#[cfg(test)]
mod tests;
