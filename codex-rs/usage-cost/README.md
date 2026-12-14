# codex-usage-cost

Turns token counts into a cost, so a session can say what it spent.

A session reports tokens: input, cached input, cache writes, output, and reasoning output. What a
person wants to know is what those tokens cost, and the answer depends on the model, on which tokens
were cached, and on whether the request was long enough to change the rate.

This crate does that arithmetic and nothing else. It performs no I/O and holds no table of its own: a
caller supplies the rates, because a price is a fact about a provider and a date, not about this
code. That keeps a stale price from being baked in and makes the arithmetic testable.

```rust
use codex_usage_cost::{Rates, Usage, cost};

let rates = Rates {
    input: 3_000_000,        // three units per million input tokens
    cached_input: 300_000,   // a tenth of that
    cache_write: 3_750_000,
    output: 15_000_000,
    reasoning_output: 15_000_000,
};
let usage = Usage { input_tokens: 1_000_000, ..Usage::default() };

let tally = cost(&usage, &rates, "$");
assert_eq!(tally.display, "$3.00");
```

## Units

A rate is **micro-units per million tokens**. A micro-unit is one millionth of the currency's base
unit, so `3_000_000` means three units per million tokens, and one million tokens at that rate costs
three units.

The arithmetic stays in integers: one kind's contribution is `tokens * rate / 1_000_000`, and the
division is the last step. A total therefore never drifts the way a chain of floating-point additions
does, and a long session's cost is exact.

The division rounds **down**, so a total never overstates what a provider will bill. A rate that does
not divide evenly contributes zero rather than a fraction.

## What the caller gets

`Tally` carries the exact cost in micro-units, the same cost rendered for a person, and a
`Breakdown` naming what each kind of token contributed. The two forms are computed together, so they
cannot disagree.

`Usage::add` and `Breakdown::add` accumulate a running session total.

## Details that matter

- **A negative counter is treated as zero.** A provider that reports one has a bug, and a negative
  cost would be worse than a missing one.
- **A zero cost reads as zero**, not as a rounded-away fraction, so a caller can tell "nothing spent"
  from "too small to show".
- **A cost below one unit keeps four decimals**, so a cheap request does not read as free.
- **Zero rates mean no price is known.** `Rates::is_zero` lets a caller say so instead of showing
  `$0.00` for a model it has no price for.
- **`Rates::flat`** is for a provider that publishes only an input and an output number.

## Verification

Run `just test -p codex-usage-cost --lib`. Coverage includes each token kind, the cache discount and
the cache-write premium, a running total, a tiny cost staying visible, a negative counter, unknown
rates, and a large session whose total is checked against hand arithmetic.
