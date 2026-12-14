//! Decides when a tool result is too large for the context, and shapes what the model sees instead.
//!
//! A tool can return a hundred thousand characters: a log, a generated file, a search result set.
//! Sending all of it spends the context window on text nobody reads, and the next turn has less room
//! for the work.
//!
//! This crate does the arithmetic and the shaping, and nothing else. It performs no I/O: a caller
//! writes the file and passes the path back in. That keeps the decision testable and lets a caller
//! put the file wherever its own storage lives.
//!
//! The shape a caller gets back names the file, says how much was left out, and keeps the head and
//! tail of the text, because a log's first lines say what ran and its last lines say how it ended.

mod shape;

pub use shape::Spilled;

/// When to spill, and how much of the text to keep.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// A result longer than this many characters is spilled. Shorter results pass through whole.
    pub max_chars: usize,
    /// How many characters of the head to keep in the shaped result.
    pub head_chars: usize,
    /// How many characters of the tail to keep in the shaped result.
    pub tail_chars: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_chars: 50_000,
            head_chars: 2_000,
            tail_chars: 1_000,
        }
    }
}

impl Limits {
    /// Whether `text` is large enough to spill.
    pub fn exceeds(&self, text: &str) -> bool {
        text.chars().count() > self.max_chars
    }
}

/// What a caller should do with one result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan {
    /// The result fits; send it as it is.
    Inline(String),
    /// The result is too large; write `full` to a file and send `shaped` in its place.
    Spill { full: String, shaped: Spilled },
}

/// Decide what to do with one tool result.
///
/// `path` is where the caller will write the full text. It is only used in the shaped result, so a
/// caller can pass the path it intends to use before writing anything.
pub fn plan(text: &str, path: &str, limits: &Limits) -> Plan {
    if !limits.exceeds(text) {
        return Plan::Inline(text.to_owned());
    }
    Plan::Spill {
        full: text.to_owned(),
        shaped: shape::shape(text, path, limits),
    }
}

#[cfg(test)]
mod tests;
