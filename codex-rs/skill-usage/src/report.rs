//! The per-skill and total picture a caller shows.

use crate::Cost;
use crate::Loaded;
use crate::cost;

/// One skill's line in a report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub name: String,
    pub cost: Cost,
    pub invocations: u64,
}

impl Item {
    /// Whether this skill was never invoked.
    pub fn is_unused(&self) -> bool {
        self.invocations == 0
    }

    /// The characters this skill costs per invocation, or `None` when it was never used.
    ///
    /// A skill invoked many times earns its cost; one invoked once at a large size may not. `None`
    /// says "cannot be computed" rather than "infinitely expensive", so a caller can sort without
    /// dividing by zero.
    pub fn chars_per_use(&self) -> Option<f64> {
        (self.invocations > 0).then(|| self.cost.chars as f64 / self.invocations as f64)
    }
}

/// What the loaded skills cost, and which ones are idle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// Every skill, ordered by cost with the largest first.
    pub items: Vec<Item>,
    /// The total characters the list costs on every turn.
    pub total_chars: usize,
    /// The total approximate tokens.
    pub total_tokens: usize,
}

/// Build a report from the skills a session loaded.
///
/// The list is ordered by cost, largest first, with the name as a tie-break so two reports of the
/// same skills read the same way. A skill with a huge description and no invocations is then the
/// first thing a caller sees, which is the one worth acting on.
pub fn report(loaded: &[Loaded]) -> Report {
    let mut items = loaded
        .iter()
        .map(|skill| Item {
            name: skill.name.clone(),
            cost: cost::estimate(&skill.name, &skill.description),
            invocations: skill.invocations,
        })
        .collect::<Vec<_>>();
    items.sort_by(|a, b| {
        b.cost
            .chars
            .cmp(&a.cost.chars)
            .then_with(|| a.name.cmp(&b.name))
    });
    let total_chars = items.iter().map(|item| item.cost.chars).sum();
    let total_tokens = items.iter().map(|item| item.cost.tokens).sum();
    Report {
        items,
        total_chars,
        total_tokens,
    }
}

/// The skills that were never invoked, largest cost first.
pub fn unused(loaded: &[Loaded]) -> Vec<Item> {
    report(loaded)
        .items
        .into_iter()
        .filter(Item::is_unused)
        .collect()
}
