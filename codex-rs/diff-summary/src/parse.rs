//! Reading a unified diff into a summary.

/// What kind of change a file saw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Added,
    Deleted,
    Renamed,
    Modified,
}

/// One file's change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    /// The path as the diff names it. For a rename this is the new path.
    pub path: String,
    /// The old path, for a rename.
    pub previous_path: Option<String>,
    pub kind: Kind,
    pub insertions: usize,
    pub deletions: usize,
    /// Whether the diff marked this file as binary, so no line counts exist.
    pub binary: bool,
}

/// The whole diff.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Summary {
    pub files: Vec<FileChange>,
    pub insertions: usize,
    pub deletions: usize,
}

impl Summary {
    /// Whether the diff changed nothing.
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    /// The files ordered by how much they changed, largest first.
    ///
    /// A reviewer wants the bulk of the change first, and a stable order for equal sizes so the
    /// output does not shuffle between runs.
    pub fn by_size(&self) -> Vec<&FileChange> {
        let mut files = self.files.iter().collect::<Vec<_>>();
        files.sort_by(|a, b| {
            let a_size = a.insertions + a.deletions;
            let b_size = b.insertions + b.deletions;
            b_size.cmp(&a_size).then_with(|| a.path.cmp(&b.path))
        });
        files
    }
}

/// Read a unified diff.
///
/// Line counts come from the body, not from the hunk headers, so a truncated diff reports what it
/// actually carries. A file with no hunks (a mode change, an empty new file) still appears, with
/// zero counts, because the reviewer needs to know it was touched.
pub fn summary(diff: &str) -> Summary {
    let mut files: Vec<FileChange> = Vec::new();
    let mut current: Option<FileChange> = None;
    let mut in_hunk = false;

    for line in diff.lines() {
        if let Some(rest) = line.strip_prefix("diff --git ") {
            // A new file begins; flush the previous one.
            if let Some(file) = current.take() {
                files.push(file);
            }
            current = Some(FileChange {
                path: path_from_git_line(rest),
                previous_path: None,
                kind: Kind::Modified,
                insertions: 0,
                deletions: 0,
                binary: false,
            });
            in_hunk = false;
            continue;
        }
        let Some(file) = current.as_mut() else {
            continue;
        };
        if line.starts_with("@@") {
            in_hunk = true;
            continue;
        }
        // Header lines that say what happened to the file.
        if !in_hunk {
            if let Some(path) = line.strip_prefix("new file mode") {
                let _ = path;
                file.kind = Kind::Added;
                continue;
            }
            if line.starts_with("deleted file mode") {
                file.kind = Kind::Deleted;
                continue;
            }
            if line.starts_with("rename from ") {
                file.previous_path = Some(line["rename from ".len()..].to_owned());
                file.kind = Kind::Renamed;
                continue;
            }
            if let Some(path) = line.strip_prefix("rename to ") {
                file.path = path.to_owned();
                file.kind = Kind::Renamed;
                continue;
            }
            if let Some(path) = line.strip_prefix("+++ ") {
                // `+++ b/path` names the new path; `/dev/null` means the file is gone.
                if path == "/dev/null" {
                    file.kind = Kind::Deleted;
                } else if let Some(rest) = path.strip_prefix("b/") {
                    file.path = rest.to_owned();
                }
                continue;
            }
            if let Some(path) = line.strip_prefix("--- ") {
                if path == "/dev/null" {
                    file.kind = Kind::Added;
                } else if let Some(rest) = path.strip_prefix("a/") {
                    // Only used when `+++` did not name a path.
                    if file.path.is_empty() {
                        file.path = rest.to_owned();
                    }
                }
                continue;
            }
            if line.starts_with("Binary files ") || line == "GIT binary patch" {
                file.binary = true;
                continue;
            }
        }
        // Body lines: a leading `+` or `-` past the header is a change.
        if in_hunk {
            if line.starts_with('+') && !line.starts_with("+++") {
                file.insertions += 1;
            } else if line.starts_with('-') && !line.starts_with("---") {
                file.deletions += 1;
            }
        }
    }
    if let Some(file) = current.take() {
        files.push(file);
    }

    let insertions = files.iter().map(|file| file.insertions).sum();
    let deletions = files.iter().map(|file| file.deletions).sum();
    Summary {
        files,
        insertions,
        deletions,
    }
}

/// The path from a `diff --git a/x b/x` line, preferring the new side.
fn path_from_git_line(rest: &str) -> String {
    // The two paths are separated by ` b/`; a path can contain spaces, so split on that marker.
    if let Some((_, right)) = rest.rsplit_once(" b/") {
        return right.to_owned();
    }
    rest.strip_prefix("a/").unwrap_or(rest).to_owned()
}
