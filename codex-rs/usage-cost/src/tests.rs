use super::Rates;
use super::Usage;
use super::cost;
use pretty_assertions::assert_eq;

/// Three units per million input, fifteen per million output, cached at a tenth.
///
/// A rate is micro-units per million tokens, so `3_000_000` is three units per million tokens.
fn rates() -> Rates {
    Rates {
        input: 3_000_000,
        cached_input: 300_000,
        cache_write: 3_750_000,
        output: 15_000_000,
        reasoning_output: 15_000_000,
    }
}

fn usage(input: i64, cached: i64, cache_write: i64, output: i64, reasoning: i64) -> Usage {
    Usage {
        input_tokens: input,
        cached_input_tokens: cached,
        cache_write_input_tokens: cache_write,
        output_tokens: output,
        reasoning_output_tokens: reasoning,
    }
}

#[test]
fn one_million_input_tokens_costs_the_input_rate() {
    let tally = cost(&usage(1_000_000, 0, 0, 0, 0), &rates(), "$");
    assert_eq!(tally.micros, 3_000_000);
    assert_eq!(tally.display, "$3.00");
}

#[test]
fn one_million_output_tokens_costs_the_output_rate() {
    let tally = cost(&usage(0, 0, 0, 1_000_000, 0), &rates(), "$");
    assert_eq!(tally.micros, 15_000_000);
    assert_eq!(tally.display, "$15.00");
}

#[test]
fn cached_tokens_cost_less_than_fresh_ones() {
    let fresh = cost(&usage(1_000_000, 0, 0, 0, 0), &rates(), "$");
    let cached = cost(&usage(0, 1_000_000, 0, 0, 0), &rates(), "$");
    assert!(cached.micros < fresh.micros, "{cached:?} vs {fresh:?}");
    assert_eq!(cached.micros, 300_000);
    assert_eq!(cached.display, "$0.3000");
}

#[test]
fn cache_writes_cost_more_than_fresh_ones() {
    let fresh = cost(&usage(1_000_000, 0, 0, 0, 0), &rates(), "$");
    let written = cost(&usage(0, 0, 1_000_000, 0, 0), &rates(), "$");
    assert!(written.micros > fresh.micros, "{written:?} vs {fresh:?}");
    assert_eq!(written.micros, 3_750_000);
}

#[test]
fn the_breakdown_adds_up_to_the_total() {
    let tally = cost(&usage(1000, 500, 200, 800, 300), &rates(), "$");
    assert_eq!(tally.breakdown.total(), tally.micros);
}

#[test]
fn a_tiny_cost_stays_visible() {
    // A thousand input tokens at three units per million is 3000 micro-units, which is 0.003.
    let tally = cost(&usage(1000, 0, 0, 0, 0), &rates(), "$");
    assert_eq!(tally.micros, 3_000);
    assert_ne!(tally.display, "$0.00", "{}", tally.display);
    assert_eq!(tally.display, "$0.0030");
}

#[test]
fn a_zero_cost_reads_as_zero() {
    let tally = cost(&usage(0, 0, 0, 0, 0), &rates(), "$");
    assert_eq!(tally.micros, 0);
    assert_eq!(tally.display, "$0.00");
}

#[test]
fn a_negative_counter_is_treated_as_zero() {
    // A provider that reports a negative count has a bug; a negative cost would be worse.
    let tally = cost(&usage(-500, 0, 0, 0, 0), &rates(), "$");
    assert_eq!(tally.micros, 0);
    assert_eq!(tally.display, "$0.00");
}

#[test]
fn zero_rates_mean_no_price_is_known() {
    let unknown = Rates::flat(0, 0);
    assert!(unknown.is_zero());
    let tally = cost(&usage(1_000_000, 0, 0, 1_000_000, 0), &unknown, "$");
    assert_eq!(tally.micros, 0);
    assert_eq!(tally.display, "$0.00");
}

#[test]
fn a_flat_rate_bills_input_and_output_alike() {
    let flat = Rates::flat(2_000_000, 2_000_000);
    let tally = cost(&usage(1_000_000, 0, 0, 1_000_000, 0), &flat, "$");
    assert_eq!(tally.micros, 4_000_000);
    assert_eq!(tally.display, "$4.00");
}

#[test]
fn usage_adds_for_a_running_total() {
    let mut total = usage(100, 20, 0, 50, 10);
    total.add(&usage(200, 40, 0, 100, 20));
    assert_eq!(total.input_tokens, 300);
    assert_eq!(total.cached_input_tokens, 60);
    assert_eq!(total.output_tokens, 150);
    assert_eq!(total.reasoning_output_tokens, 30);
}

#[test]
fn breakdowns_add_for_a_running_total() {
    let a = cost(&usage(1000, 0, 0, 500, 0), &rates(), "$");
    let b = cost(&usage(2000, 0, 0, 1000, 0), &rates(), "$");
    let mut total = a.breakdown;
    total.add(&b.breakdown);
    assert_eq!(total.total(), a.micros + b.micros);
}

#[test]
fn an_empty_usage_is_recognised() {
    assert!(usage(0, 0, 0, 0, 0).is_empty());
    assert!(!usage(1, 0, 0, 0, 0).is_empty());
    assert!(!usage(0, 0, 0, 0, 1).is_empty());
}

#[test]
fn a_currency_code_is_used_as_given() {
    let tally = cost(&usage(1_000_000, 0, 0, 0, 0), &rates(), "EUR ");
    assert_eq!(tally.display, "EUR 3.00");
}

#[test]
fn the_arithmetic_is_exact_for_a_large_session() {
    // A long session: 10 million input, 5 million cached, 2 million output.
    let tally = cost(
        &usage(10_000_000, 5_000_000, 0, 2_000_000, 0),
        &rates(),
        "$",
    );
    // 10*3 + 5*0.3 + 2*15 = 30 + 1.5 + 30 = 61.5 units
    assert_eq!(tally.micros, 61_500_000);
    assert_eq!(tally.display, "$61.50");
}

#[test]
fn a_fraction_of_a_micro_unit_rounds_down() {
    // One input token at three units per million is three micro-units exactly.
    let one = cost(&usage(1, 0, 0, 0, 0), &rates(), "$");
    assert_eq!(one.micros, 3);
    // A rate that does not divide evenly rounds down rather than up, so a total never overstates.
    let odd = Rates::flat(1, 1);
    let tiny = cost(&usage(1, 0, 0, 0, 0), &odd, "$");
    assert_eq!(tiny.micros, 0);
}
