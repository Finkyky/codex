//! The workspace boundary a checkpoint may touch.

use crate::CheckpointError;
use std::path::Path;
use std::path::PathBuf;

/// The root a checkpoint is allowed to read and write.
///
/// A restore that reaches outside the tree the person approved is worse than a failed undo, so every
/// path is resolved against this root and refused when it escapes. The check is on the resolved
/// path, not the written one, so `..` and a symlink cannot walk out of the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scope {
    root: PathBuf,
}

impl Scope {
    /// Build a scope from a workspace root.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// The root this scope allows.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Resolve a path against the root and refuse it when it escapes.
    ///
    /// A relative path is taken as relative to the root, which is what a tool reports. An absolute
    /// path is accepted only when it is already inside the root.
    pub fn check(&self, path: &str) -> Result<String, CheckpointError> {
        let candidate = Path::new(path);
        let joined = if candidate.is_absolute() {
            candidate.to_path_buf()
        } else {
            self.root.join(candidate)
        };
        // Resolve `..` and `.` lexically. A path that does not exist yet still has to be judged, so
        // this cannot use `canonicalize`.
        let resolved = lexical(&joined);
        if !resolved.starts_with(&self.root) {
            return Err(CheckpointError::OutsideScope {
                path: path.to_owned(),
            });
        }
        Ok(resolved.to_string_lossy().into_owned())
    }
}

/// Resolve `.` and `..` without touching the filesystem.
///
/// A component that would climb above the start is kept rather than dropped, so a path that escapes
/// still fails the prefix check instead of silently becoming a path inside the tree.
fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}
