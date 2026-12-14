//! Runs a set of agent steps in dependency order, and lets a failed run resume without redoing work.
//!
//! A turn can need several agents: one to read the tests, one to read the code, one to write the fix,
//! one to review it. Today each is spawned by hand, and when the third fails the first two run again
//! on the next attempt, spending the same tokens for the same answer.
//!
//! This crate holds the plan and the run state. It performs no I/O and spawns nothing: a caller asks
//! what is ready, runs it, and reports the outcome back. That keeps the ordering rules testable and
//! lets a caller drive the work however its own executor works.
//!
//! ## What a run guarantees
//!
//! A step runs only after every step it depends on has completed. A step that failed blocks its
//! dependents and nothing else, so independent work still finishes.
//!
//! A finished step is never run twice. A resumed run serves its result from the journal, which is the
//! whole point: the second attempt costs only what actually failed.

mod journal;
mod plan;
mod run;

pub use journal::Journal;
pub use journal::Outcome;
pub use plan::Plan;
pub use plan::Step;
pub use run::Ready;
pub use run::State;
pub use run::Status;

use std::fmt;

/// Why a plan could not be built or advanced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkflowError {
    /// A step names a dependency that is not in the plan.
    UnknownDependency { step: String, depends_on: String },
    /// Two steps share a name, so a result could not be attributed.
    DuplicateStep { step: String },
    /// The dependency graph has a cycle, naming the steps involved.
    Cycle { steps: Vec<String> },
    /// A step was reported finished that was never ready.
    NotReady { step: String },
    /// A step was reported twice.
    AlreadyFinished { step: String },
}

impl fmt::Display for WorkflowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownDependency { step, depends_on } => {
                write!(
                    f,
                    "{step} depends on {depends_on}, which is not in the plan"
                )
            }
            Self::DuplicateStep { step } => write!(f, "{step} appears twice"),
            Self::Cycle { steps } => write!(f, "cycle between {}", steps.join(", ")),
            Self::NotReady { step } => write!(f, "{step} is not ready to run"),
            Self::AlreadyFinished { step } => write!(f, "{step} already finished"),
        }
    }
}

impl std::error::Error for WorkflowError {}

#[cfg(test)]
mod tests;
