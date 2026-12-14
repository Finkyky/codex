//! What one path held before a turn, and how to put it back.

use crate::CheckpointError;
use std::collections::BTreeMap;

/// What a path held before the turn touched it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    /// The file existed, with these bytes.
    Present(Vec<u8>),
    /// The file did not exist, so a restore removes it.
    Absent,
}

impl Entry {
    /// Put this path back the way it was.
    pub(super) fn restore(&self, path: &str) -> Result<(), CheckpointError> {
        match self {
            Self::Present(bytes) => {
                // A file the turn created may sit in a directory the turn also created.
                if let Some(parent) = std::path::Path::new(path).parent()
                    && !parent.as_os_str().is_empty()
                {
                    std::fs::create_dir_all(parent).map_err(|error| {
                        CheckpointError::Unwritable {
                            path: path.to_owned(),
                            reason: error.to_string(),
                        }
                    })?;
                }
                std::fs::write(path, bytes).map_err(|error| CheckpointError::Unwritable {
                    path: path.to_owned(),
                    reason: error.to_string(),
                })
            }
            Self::Absent => match std::fs::remove_file(path) {
                Ok(()) => Ok(()),
                // Already gone is the state a restore wants, so it is not a failure.
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(error) => Err(CheckpointError::Unwritable {
                    path: path.to_owned(),
                    reason: error.to_string(),
                }),
            },
        }
    }
}

/// A captured set of paths, independent of the checkpoint that made it.
///
/// A caller keeps a snapshot per turn, so a restore can be offered for an older turn without holding
/// the checkpoint that produced it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub(super) entries: BTreeMap<String, Entry>,
}

impl Snapshot {
    /// How many paths this snapshot holds.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether this snapshot holds nothing.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The paths this snapshot holds, in a stable order.
    pub fn paths(&self) -> Vec<&str> {
        self.entries.keys().map(String::as_str).collect()
    }

    /// What this snapshot holds for one path.
    pub fn entry(&self, path: &str) -> Option<&Entry> {
        self.entries.get(path)
    }
}
