//! The steps and their dependencies, checked once when the plan is built.

use crate::WorkflowError;
use std::collections::BTreeMap;
use std::collections::BTreeSet;

/// One unit of work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// A name unique within the plan, used to attribute a result.
    pub name: String,
    /// The steps that must complete before this one runs.
    pub depends_on: Vec<String>,
}

impl Step {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            depends_on: Vec::new(),
        }
    }

    /// Add a dependency.
    pub fn after(mut self, step: impl Into<String>) -> Self {
        self.depends_on.push(step.into());
        self
    }
}

/// A set of steps whose dependencies form a valid order.
///
/// Building a plan checks the graph once, so a run never has to ask whether a dependency exists or
/// whether the graph is a cycle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    steps: Vec<Step>,
}

impl Plan {
    /// Build a plan, refusing an unknown dependency, a duplicate name, or a cycle.
    pub fn new(steps: Vec<Step>) -> Result<Self, WorkflowError> {
        let mut by_name = BTreeMap::new();
        for step in &steps {
            if by_name.insert(step.name.clone(), step).is_some() {
                return Err(WorkflowError::DuplicateStep {
                    step: step.name.clone(),
                });
            }
        }
        for step in &steps {
            for dependency in &step.depends_on {
                if !by_name.contains_key(dependency) {
                    return Err(WorkflowError::UnknownDependency {
                        step: step.name.clone(),
                        depends_on: dependency.clone(),
                    });
                }
            }
        }
        if let Some(steps) = cycle(&steps) {
            return Err(WorkflowError::Cycle { steps });
        }
        Ok(Self { steps })
    }

    /// The steps, in the order they were declared.
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// How many steps the plan holds.
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    /// Whether the plan holds nothing.
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// The step with this name, if the plan holds one.
    pub fn step(&self, name: &str) -> Option<&Step> {
        self.steps.iter().find(|step| step.name == name)
    }
}

/// Find a cycle, returning the steps on it.
///
/// A depth-first walk that marks a node while its own subtree is being visited: reaching a marked
/// node again means the walk came back to itself, which is a cycle. The returned list is the walk
/// from the repeated node, so a message can name the loop rather than the whole graph.
fn cycle(steps: &[Step]) -> Option<Vec<String>> {
    let by_name = steps
        .iter()
        .map(|step| (step.name.as_str(), step))
        .collect::<BTreeMap<_, _>>();
    let mut done = BTreeSet::new();
    let mut path = Vec::new();
    let mut on_path = BTreeSet::new();

    fn walk<'a>(
        name: &'a str,
        by_name: &BTreeMap<&'a str, &'a Step>,
        done: &mut BTreeSet<&'a str>,
        path: &mut Vec<String>,
        on_path: &mut BTreeSet<&'a str>,
    ) -> Option<Vec<String>> {
        if done.contains(name) {
            return None;
        }
        if !on_path.insert(name) {
            // The walk reached a node already on its own path: report from there.
            let start = path.iter().position(|step| step == name).unwrap_or(0);
            return Some(path[start..].to_vec());
        }
        path.push(name.to_owned());
        if let Some(step) = by_name.get(name) {
            for dependency in &step.depends_on {
                if let Some(found) = walk(dependency, by_name, done, path, on_path) {
                    return Some(found);
                }
            }
        }
        path.pop();
        on_path.remove(name);
        done.insert(name);
        None
    }

    for step in steps {
        if let Some(found) = walk(&step.name, &by_name, &mut done, &mut path, &mut on_path) {
            return Some(found);
        }
    }
    None
}
