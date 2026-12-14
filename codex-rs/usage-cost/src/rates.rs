//! The rates a caller supplies, in micro-units per million tokens.

/// What one million tokens of each kind costs, in micro-units of currency.
///
/// A micro-unit is one millionth of the currency's base unit. So a rate of `3_000_000` means three
/// units per million tokens, and one million tokens at that rate costs three units, which is
/// `3_000_000` micro-units. The arithmetic stays in integers, so a total is exact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rates {
    /// A fresh input token.
    pub input: u64,
    /// A cached input token, which a provider bills below a fresh one.
    pub cached_input: u64,
    /// A token written to the cache, which a provider bills above a fresh one.
    pub cache_write: u64,
    /// An output token.
    pub output: u64,
    /// A reasoning output token. Providers that bill it separately set this; others set it equal to
    /// `output`, because a reasoning token still leaves the model.
    pub reasoning_output: u64,
}

impl Rates {
    /// Rates for a model that bills one price for input and one for output, with no cache discount.
    ///
    /// A caller with a real price table uses the struct literal instead; this is for a provider
    /// that publishes only two numbers.
    pub fn flat(input: u64, output: u64) -> Self {
        Self {
            input,
            cached_input: input,
            cache_write: input,
            output,
            reasoning_output: output,
        }
    }

    /// Whether every rate is zero, which means the caller has no price for this model.
    pub fn is_zero(&self) -> bool {
        self.input == 0
            && self.cached_input == 0
            && self.cache_write == 0
            && self.output == 0
            && self.reasoning_output == 0
    }
}
