//! The arithmetic: usage times rates, kept exact and reported both ways.

use crate::Rates;
use crate::Usage;

/// What each kind of token contributed, in micro-units.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Breakdown {
    pub input: u64,
    pub cached_input: u64,
    pub cache_write: u64,
    pub output: u64,
    pub reasoning_output: u64,
}

impl Breakdown {
    /// The total across every kind, in micro-units.
    pub fn total(&self) -> u64 {
        self.input + self.cached_input + self.cache_write + self.output + self.reasoning_output
    }

    /// Add another breakdown, for a running session total.
    pub fn add(&mut self, other: &Self) {
        self.input += other.input;
        self.cached_input += other.cached_input;
        self.cache_write += other.cache_write;
        self.output += other.output;
        self.reasoning_output += other.reasoning_output;
    }
}

/// A cost, in both micro-units and a rendered string, so a caller never re-derives one from the
/// other and the two cannot disagree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tally {
    /// The exact cost in micro-units.
    pub micros: u64,
    /// The same cost rendered for a person, with the currency's own symbol or code.
    pub display: String,
    /// What each kind of token contributed.
    pub breakdown: Breakdown,
}

/// Cost one usage record at the given rates.
///
/// A rate is micro-units per million tokens, so one kind's contribution is
/// `tokens * rate / 1_000_000`. The division is the last step and rounds down, which keeps a total
/// from overstating what a provider will bill. A negative counter is treated as zero, because a
/// provider that reports one has a bug and a negative cost would be worse than a missing one.
pub fn cost(usage: &Usage, rates: &Rates, currency: &str) -> Tally {
    let count = |value: i64| u64::try_from(value).unwrap_or(0);
    let part = |tokens: i64, rate: u64| count(tokens) * rate / 1_000_000;
    let breakdown = Breakdown {
        input: part(usage.input_tokens, rates.input),
        cached_input: part(usage.cached_input_tokens, rates.cached_input),
        cache_write: part(usage.cache_write_input_tokens, rates.cache_write),
        output: part(usage.output_tokens, rates.output),
        reasoning_output: part(usage.reasoning_output_tokens, rates.reasoning_output),
    };
    let micros = breakdown.total();
    Tally {
        micros,
        display: render(micros, currency),
        breakdown,
    }
}

/// Render micro-units as a currency amount.
///
/// A cost below one unit keeps enough decimals to stay non-zero, so a cheap request does not read as
/// free. A cost of exactly zero reads as zero, not as a rounded-away fraction.
fn render(micros: u64, currency: &str) -> String {
    if micros == 0 {
        return format!("{currency}0.00");
    }
    let units = micros / 1_000_000;
    let remainder = micros % 1_000_000;
    if units > 0 {
        // Two decimals are enough once the amount is a whole unit or more.
        let cents = remainder / 10_000;
        return format!("{currency}{units}.{cents:02}");
    }
    // Below one unit: keep four decimals so a small cost stays visible.
    let ten_thousandths = remainder / 100;
    if ten_thousandths > 0 {
        return format!("{currency}0.{ten_thousandths:04}");
    }
    format!("{currency}0.0001")
}
