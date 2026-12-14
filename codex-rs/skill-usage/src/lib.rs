//! Measures what each loaded skill costs in context, and which ones never get used.
//!
//! Every loaded skill puts its name and description into the prompt so the model knows it may ask for
//! one. That is a real cost paid on every turn, and it grows with the list: ten skills with a
//! paragraph each is a page of prompt spent before the person has asked anything.
//!
//! This crate answers two questions: what does each skill cost, and which ones have never been
//! invoked? A caller decides what to do with the answer — prune, shorten a description, or leave it.
//!
//! It performs no I/O. A caller hands it the skills it loaded and the count of times each was
//! invoked, which keeps the arithmetic testable and lets a caller read the counts from wherever it
//! already records them.

mod cost;
mod report;

pub use cost::Cost;
pub use cost::estimate;
pub use report::Item;
pub use report::Report;
pub use report::report;
pub use report::unused;

/// One loaded skill, as the caller knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loaded {
    /// The skill's name, which is what appears in the prompt list.
    pub name: String,
    /// The description the model sees, which is the bulk of the cost.
    pub description: String,
    /// How many times this skill has been invoked in the session.
    pub invocations: u64,
}

impl Loaded {
    pub fn new(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            invocations: 0,
        }
    }

    /// Record how many times this skill was invoked.
    pub fn invoked(mut self, count: u64) -> Self {
        self.invocations = count;
        self
    }
}

#[cfg(test)]
mod tests;
