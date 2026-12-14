//! Summarises a unified diff: which files changed, how much, and what kind of change it was.
//!
//! A turn can touch thirty files. The diff itself is what a reviewer reads, but before reading it
//! they want the shape: how many files, how many lines, which ones are new, which are gone, and
//! where the bulk of the change sits.
//!
//! This crate reads a unified diff and answers that. It performs no I/O and runs no `git`: a caller
//! hands it the diff text it already has. That keeps the summary testable and lets a caller use it
//! on a diff from anywhere.
//!
//! It counts lines rather than trusting the hunk headers, because a truncated diff has headers that
//! promise more than the body delivers, and a summary that repeats the promise is wrong.

mod parse;

pub use parse::FileChange;
pub use parse::Kind;
pub use parse::Summary;
pub use parse::summary;

/// Render a summary as the few lines a caller shows before the diff itself.
///
/// `width` bounds the path column, so a deep path is shortened from the left rather than pushing the
/// counts off the line.
pub fn render(summary: &Summary, width: usize) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "{} file{} changed, {} insertion{}(+), {} deletion{}(-)\n",
        summary.files.len(),
        if summary.files.len() == 1 { "" } else { "s" },
        summary.insertions,
        if summary.insertions == 1 { "" } else { "s" },
        summary.deletions,
        if summary.deletions == 1 { "" } else { "s" },
    ));
    let path_width = summary
        .files
        .iter()
        .map(|file| file.path.chars().count())
        .max()
        .unwrap_or(0)
        .min(width.saturating_sub(20));
    for file in &summary.files {
        let marker = match file.kind {
            Kind::Added => "A",
            Kind::Deleted => "D",
            Kind::Renamed => "R",
            Kind::Modified => "M",
        };
        let path = shorten(&file.path, path_width);
        out.push_str(&format!(
            "  {marker} {path:<path_width$}  +{:<5} -{}\n",
            file.insertions,
            file.deletions,
            path_width = path_width,
        ));
    }
    out
}

/// Shorten a path from the left with an ellipsis, keeping the file name whole.
fn shorten(path: &str, width: usize) -> String {
    let len = path.chars().count();
    if len <= width {
        return path.to_owned();
    }
    if width <= 1 {
        return "…".to_owned();
    }
    let keep = width - 1;
    let tail = path
        .chars()
        .rev()
        .take(keep)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<String>();
    format!("…{tail}")
}

#[cfg(test)]
mod tests;
