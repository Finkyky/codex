//! Axis arithmetic shared by the renderers: ranges, ticks, and compact value labels.

/// The lowest and highest value across every point, or `None` when there are no points.
pub(super) fn extent(series: &[super::Series]) -> Option<(f64, f64)> {
    let mut low = f64::INFINITY;
    let mut high = f64::NEG_INFINITY;
    for value in series.iter().flat_map(|item| &item.points) {
        low = low.min(*value);
        high = high.max(*value);
    }
    (low <= high).then_some((low, high))
}

/// A value's height within `rows`, where the top row is `rows - 1` and the bottom is 0.
///
/// A flat series sits on the bottom row rather than dividing by a zero range.
pub(super) fn level(value: f64, low: f64, high: f64, rows: usize) -> usize {
    if rows == 0 {
        return 0;
    }
    if high <= low {
        return 0;
    }
    let fraction = (value - low) / (high - low);
    let scaled = (fraction * (rows - 1) as f64).round();
    (scaled.max(0.0) as usize).min(rows - 1)
}

/// A short label for an axis value: integers stay whole, fractions keep two significant digits.
pub(super) fn label(value: f64) -> String {
    if value == 0.0 {
        return "0".to_owned();
    }
    let magnitude = value.abs();
    if magnitude >= 1_000_000.0 {
        return format!("{:.1}M", value / 1_000_000.0);
    }
    if magnitude >= 1_000.0 {
        return format!("{:.1}k", value / 1_000.0);
    }
    if value.fract() == 0.0 {
        return format!("{value:.0}");
    }
    format!("{value:.2}")
}

/// The widest label an axis needs for this range.
pub(super) fn label_width(low: f64, high: f64) -> usize {
    use unicode_width::UnicodeWidthStr;
    label(low).width().max(label(high).width())
}
