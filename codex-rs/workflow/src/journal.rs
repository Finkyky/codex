//! What each step produced, kept so a resumed run does not redo it.

use std::collections::BTreeMap;

/// How a step ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The step finished, with whatever the caller wants to keep.
    Completed(String),
    /// The step failed, with the reason. Its dependents are blocked; nothing else is.
    Failed(String),
    /// The step was stopped before it finished. Treated as not done, so a resume runs it again.
    Stopped,
}

impl Outcome {
    /// Whether this outcome lets a dependent run.
    pub fn is_completed(&self) -> bool {
        matches!(self, Self::Completed(_))
    }

    /// Whether this outcome is final, so a resume does not run the step again.
    pub fn is_final(&self) -> bool {
        matches!(self, Self::Completed(_) | Self::Failed(_))
    }
}

/// The results of a run, in the order the steps finished.
///
/// A journal is what makes a resume cheap: a step with a final outcome is served from here instead of
/// running again. A stopped step is deliberately not final, because stopping says nothing about the
/// work.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Journal {
    outcomes: BTreeMap<String, Outcome>,
}

impl Journal {
    pub fn new() -> Self {
        Self::default()
    }

    /// Record how a step ended, replacing an earlier non-final outcome.
    pub fn record(&mut self, step: impl Into<String>, outcome: Outcome) {
        self.outcomes.insert(step.into(), outcome);
    }

    /// How a step ended, if it has.
    pub fn outcome(&self, step: &str) -> Option<&Outcome> {
        self.outcomes.get(step)
    }

    /// Whether a step has a final outcome, so a resume serves it rather than running it.
    pub fn is_final(&self, step: &str) -> bool {
        self.outcomes.get(step).is_some_and(Outcome::is_final)
    }

    /// Whether a step completed, so its dependents may run.
    pub fn is_completed(&self, step: &str) -> bool {
        self.outcomes.get(step).is_some_and(Outcome::is_completed)
    }

    /// The steps with a final outcome, in a stable order.
    pub fn finished(&self) -> Vec<&str> {
        self.outcomes
            .iter()
            .filter(|(_, outcome)| outcome.is_final())
            .map(|(step, _)| step.as_str())
            .collect()
    }

    /// How many steps have a final outcome.
    pub fn len(&self) -> usize {
        self.outcomes
            .values()
            .filter(|outcome| outcome.is_final())
            .count()
    }

    /// Whether no step has a final outcome.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
