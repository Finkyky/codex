//! Bounded, terminal-native charts for tool output and transcripts.
//!
//! Renders a small set of series as plain Unicode text: sparklines, bar charts, and stacked
//! columns. Every entry point is deterministic, performs no I/O, and returns an error rather than
//! a partial chart, so a caller can fall back to the raw numbers.
//!
//! The crate never emits ANSI escapes. Callers apply their own theme, the same way the Mermaid
//! renderer leaves colour to its host.

mod bars;
mod columns;
mod numbers;
mod spark;

pub use bars::bars;
pub use columns::columns;
pub use spark::sparkline;

use std::fmt;

/// A chart cannot be drawn faithfully from the given input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChartError {
    /// No series, or a series with no points.
    Empty,
    /// More series or points than the renderer accepts.
    Limit,
    /// A value is NaN or infinite, so it has no place on an axis.
    NotFinite,
    /// A label or the finished chart is wider than the caller's budget.
    TooWide,
}

impl fmt::Display for ChartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "chart has no data",
            Self::Limit => "chart exceeds renderer limits",
            Self::NotFinite => "chart value is not finite",
            Self::TooWide => "chart exceeds available width",
        })
    }
}

impl std::error::Error for ChartError {}

/// Most series one chart may carry.
const MAX_SERIES: usize = 8;
/// Most points one series may carry.
const MAX_POINTS: usize = 512;
/// Most bars or labels a categorical chart may carry.
const MAX_CATEGORIES: usize = 40;
/// Most display cells a chart may occupy.
const MAX_CELLS: usize = 32 * 1024;

/// One named series of values, in input order.
#[derive(Debug, Clone, PartialEq)]
pub struct Series {
    pub name: String,
    pub points: Vec<f64>,
}

impl Series {
    pub fn new(name: impl Into<String>, points: Vec<f64>) -> Self {
        Self {
            name: name.into(),
            points,
        }
    }
}

/// Shared input checks. Every renderer runs these before laying anything out.
fn validate(series: &[Series]) -> Result<(), ChartError> {
    if series.is_empty() || series.iter().all(|item| item.points.is_empty()) {
        return Err(ChartError::Empty);
    }
    if series.len() > MAX_SERIES {
        return Err(ChartError::Limit);
    }
    if series.iter().any(|item| item.points.len() > MAX_POINTS) {
        return Err(ChartError::Limit);
    }
    if series
        .iter()
        .flat_map(|item| &item.points)
        .any(|value| !value.is_finite())
    {
        return Err(ChartError::NotFinite);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
