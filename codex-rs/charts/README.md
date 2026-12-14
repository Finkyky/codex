# codex-charts

Bounded, terminal-native charts for tool output and transcripts.

Three renderers, all plain Unicode text with no ANSI escapes: a sparkline strip, a bar chart, and
stacked columns. Callers apply their own theme, the same way the Mermaid renderer leaves colour to
its host. The crate performs no I/O and returns an error rather than a partial chart, so a caller
can fall back to the raw numbers.

## Forms

| Function | What it shows | Axis |
| --- | --- | --- |
| `sparkline` | one line per series, with its name and range | time |
| `bars` | one bar per named category, optionally two series side by side | category |
| `columns` | one column per period, each split into its series | time |

```rust
use codex_charts::{Series, sparkline};

let chart = sparkline(
    &[
        Series::new("cpu %", vec![12.0, 45.0, 72.0, 30.0, 15.0]),
        Series::new("mem %", vec![30.0, 33.0, 34.0, 36.0, 39.0]),
    ],
    /*width*/ 60,
)?;
```

```
cpu % ▁▃▇▂▁ 12…72
mem % ▁▃▃▅▇ 30…39
```

## Behaviour

- **Width is a budget, not a hint.** Every renderer takes the caller's width and returns `TooWide`
  rather than emitting a line past it.
- **Long series are sampled, not truncated.** A series longer than the room left for it keeps its
  first and last points and its overall shape.
- **A flat series sits on the bottom row** instead of dividing by a zero range.
- **Nothing is guessed.** A value that is NaN or infinite returns `NotFinite`; a stack with a
  negative value returns `NotFinite`; mismatched series lengths return `Empty`.
- **Labels never cover data.** Bar values sit on their own row above the plot, and each category
  gets a slot wide enough for the widest thing drawn in it.

## Limits

Source data is capped at 8 series, 512 points per series, and 40 categories. A finished chart is
capped at 32 KiB. Exceeding any of these returns `Limit` so the caller can aggregate first rather
than silently losing resolution.

## Verification

Run `just test -p codex-charts --lib`. Coverage includes sampling a 500-point series into a narrow
budget, flat and single-point series, every rejection path, and a check that no rendered line
exceeds the requested width.
