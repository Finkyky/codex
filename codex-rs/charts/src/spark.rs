//! A one-line sparkline per series, with the series name and its range beside it.

use super::ChartError;
use super::MAX_CELLS;
use super::Series;
use super::numbers;
use super::validate;
use unicode_width::UnicodeWidthStr;

/// Block glyphs from empty to full, used to show a value's height in one cell.
const LEVELS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

/// Draw one line per series: `name ▁▂▃▅▇ 12.5…48.0`.
///
/// `width` is the caller's budget for the whole chart, name and range included. Points beyond the
/// room left for the sparkline are sampled evenly rather than truncated, so the shape of the whole
/// series survives.
pub fn sparkline(series: &[Series], width: usize) -> Result<String, ChartError> {
    validate(series)?;
    let name_width = series
        .iter()
        .map(|item| item.name.width())
        .max()
        .unwrap_or(0);
    let range_width = series
        .iter()
        .map(|item| {
            let (low, high) = numbers::extent(std::slice::from_ref(item)).unwrap_or((0.0, 0.0));
            numbers::label(low).width() + numbers::label(high).width() + 3
        })
        .max()
        .unwrap_or(0);
    // name + space + sparkline + space + range
    let fixed = name_width + 1 + 1 + range_width;
    if fixed + 1 > width {
        return Err(ChartError::TooWide);
    }
    let cells = width - fixed;

    let mut lines = Vec::with_capacity(series.len());
    for item in series {
        let (low, high) = numbers::extent(std::slice::from_ref(item)).unwrap_or((0.0, 0.0));
        let sampled = sample(&item.points, cells);
        let mut line = String::new();
        line.push_str(&item.name);
        line.push_str(&" ".repeat(name_width - item.name.width()));
        line.push(' ');
        for value in &sampled {
            let step = numbers::level(*value, low, high, LEVELS.len());
            line.push(LEVELS[step]);
        }
        line.push(' ');
        line.push_str(&format!("{}…{}", numbers::label(low), numbers::label(high)));
        lines.push(line);
    }
    let chart = lines.join("\n");
    if chart.len() > MAX_CELLS {
        return Err(ChartError::Limit);
    }
    Ok(chart)
}

/// Reduce `points` to at most `cells` values, keeping the first and last and the shape between.
fn sample(points: &[f64], cells: usize) -> Vec<f64> {
    if cells == 0 {
        return Vec::new();
    }
    if points.len() <= cells {
        return points.to_vec();
    }
    if cells == 1 {
        return vec![points[points.len() - 1]];
    }
    let last = points.len() - 1;
    (0..cells)
        .map(|index| {
            // Map each output cell onto the input range, rounding to the nearest source point.
            let position = index * last / (cells - 1);
            points[position.min(last)]
        })
        .collect()
}
