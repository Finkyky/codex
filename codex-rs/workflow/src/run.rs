//! Advancing a run: what is ready, what is blocked, and what is done.

use crate::Journal;
use crate::Outcome;
use crate::Plan;
use crate::WorkflowError;

/// What a caller should do with one step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Every dependency completed, so the step may run now.
    Ready,
    /// A dependency failed, so the step cannot run.
    Blocked,
    /// The step has a final outcome; a resume serves it from the journal.
    Done,
    /// A dependency has not finished yet, so the step waits.
    Waiting,
    /// The step was stopped and has not been run again.
    Stopped,
}

/// The state of a run.
#[derive(Debug, Clone)]
pub struct State {
    plan: Plan,
    journal: Journal,
}

impl State {
    /// Start a run from a plan, with nothing done.
    pub fn new(plan: Plan) -> Self {
        Self {
            plan,
            journal: Journal::new(),
        }
    }

    /// Resume a run from a plan and the journal it left behind.
    pub fn resume(plan: Plan, journal: Journal) -> Self {
        Self { plan, journal }
    }

    /// The plan this run follows.
    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    /// The journal this run has recorded.
    pub fn journal(&self) -> &Journal {
        &self.journal
    }

    /// What a caller should do with one step.
    pub fn status(&self, step: &str) -> Option<Status> {
        let definition = self.plan.step(step)?;
        match self.journal.outcome(step) {
            Some(outcome) if outcome.is_final() => return Some(Status::Done),
            Some(Outcome::Stopped) => return Some(Status::Stopped),
            _ => {}
        }
        // A dependency that failed blocks this step; one that has not finished makes it wait.
        let mut waiting = false;
        for dependency in &definition.depends_on {
            match self.journal.outcome(dependency) {
                Some(Outcome::Failed(_)) => return Some(Status::Blocked),
                Some(outcome) if outcome.is_completed() => {}
                _ => waiting = true,
            }
        }
        Some(if waiting {
            Status::Waiting
        } else {
            Status::Ready
        })
    }

    /// Every step that may run now, in declaration order.
    pub fn ready(&self) -> Vec<Ready> {
        self.plan
            .steps()
            .iter()
            .filter(|step| self.status(&step.name) == Some(Status::Ready))
            .map(|step| Ready {
                name: step.name.clone(),
            })
            .collect()
    }

    /// Whether every step has a final outcome.
    pub fn is_finished(&self) -> bool {
        self.plan
            .steps()
            .iter()
            .all(|step| self.journal.is_final(&step.name))
    }

    /// Whether any step failed.
    pub fn has_failure(&self) -> bool {
        self.plan
            .steps()
            .iter()
            .any(|step| matches!(self.journal.outcome(&step.name), Some(Outcome::Failed(_))))
    }

    /// Whether any step is blocked by a failure.
    pub fn blocked(&self) -> Vec<&str> {
        self.plan
            .steps()
            .iter()
            .filter(|step| self.status(&step.name) == Some(Status::Blocked))
            .map(|step| step.name.as_str())
            .collect()
    }

    /// Record how a step ended.
    ///
    /// A step that is not ready cannot be reported, which catches a caller that ran work out of
    /// order or reported a step twice.
    pub fn record(&mut self, step: &str, outcome: Outcome) -> Result<(), WorkflowError> {
        if self.plan.step(step).is_none() {
            return Err(WorkflowError::NotReady {
                step: step.to_owned(),
            });
        }
        if self.journal.is_final(step) {
            return Err(WorkflowError::AlreadyFinished {
                step: step.to_owned(),
            });
        }
        self.journal.record(step, outcome);
        Ok(())
    }
}

/// A step that may run now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ready {
    pub name: String,
}
