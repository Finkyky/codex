//! Turns token counts into a cost, so a session can say what it spent.
//!
//! A session reports tokens: input, cached input, cache writes, output, and reasoning output. What a
//! person wants to know is what those tokens cost, and the answer depends on the model, on which
//! tokens were cached, and on whether the request was long enough to change the rate.
//!
//! This crate does that arithmetic and nothing else. It performs no I/O and holds no table of its
//! own: a caller supplies the rates, because a price is a fact about a provider and a date, not
//! about this code. That keeps a stale price from being baked in and makes the arithmetic testable.
//!
//! Every rate is in micro-units of currency per million tokens, so the arithmetic stays in integers
//! and a total never drifts the way a chain of floating-point additions does.

mod rates;
mod tally;

pub use rates::Rates;
pub use tally::Breakdown;
pub use tally::Tally;
pub use tally::cost;

/// Token counts for one request or one session.
///
/// The field names match the protocol's usage record, so a caller passes what it already has.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Usage {
    pub input_tokens: i64,
    pub cached_input_tokens: i64,
    pub cache_write_input_tokens: i64,
    pub output_tokens: i64,
    pub reasoning_output_tokens: i64,
}

impl Usage {
    /// Whether every counter is zero, so a caller can skip a request that reported nothing.
    pub fn is_empty(&self) -> bool {
        self.input_tokens == 0
            && self.cached_input_tokens == 0
            && self.cache_write_input_tokens == 0
            && self.output_tokens == 0
            && self.reasoning_output_tokens == 0
    }

    /// Add another record's counters, for a running session total.
    pub fn add(&mut self, other: &Self) {
        self.input_tokens += other.input_tokens;
        self.cached_input_tokens += other.cached_input_tokens;
        self.cache_write_input_tokens += other.cache_write_input_tokens;
        self.output_tokens += other.output_tokens;
        self.reasoning_output_tokens += other.reasoning_output_tokens;
    }
}

#[cfg(test)]
mod tests;
