//! Stacked columns: one column per period, each split into its series.

use super::ChartError;
use super::MAX_CELLS;
use super::MAX_POINTS;
use super::Series;
use super::numbers;
use super::validate;

/// Draw one column per point index, each column stacked from the series in order.
///
/// Stacking is only meaningful when the values add up, so every series must have the same number
/// of points. The tallest stack sets the axis, and each series keeps its own glyph so the parts
/// stay tellable apart without colour.
pub fn columns(series: &[Series], width: usize, height: usize) -> Result<String, ChartError> {
    validate(series)?;
    let count = series[0].points.len();
    if count == 0 {
        return Err(ChartError::Empty);
    }
    if count > MAX_POINTS {
        return Err(ChartError::Limit);
    }
    if series.iter().any(|item| item.points.len() != count) {
        return Err(ChartError::Empty);
    }
    // Stacks are drawn upward from zero, so a negative value has no place here.
    if series
        .iter()
        .flat_map(|item| &item.points)
        .any(|value| *value < 0.0)
    {
        return Err(ChartError::NotFinite);
    }
    let totals = (0..count)
        .map(|index| series.iter().map(|item| item.points[index]).sum::<f64>())
        .collect::<Vec<_>>();
    let high = totals.iter().copied().fold(0.0_f64, f64::max);
    let rows = height.max(2);

    let axis = numbers::label_width(0.0, high) + 1;
    // One column per period, one space apart.
    let total = axis + count * 2;
    if total > width {
        return Err(ChartError::TooWide);
    }

    let glyphs = ['█', '▓', '▒', '░', '▚', '▞', '▙', '▟'];
    let mut grid = vec![vec![' '; total]; rows + 1];
    for (index, ch) in numbers::label(high).chars().enumerate() {
        grid[0][index] = ch;
    }
    for (index, ch) in "0".chars().enumerate() {
        grid[rows - 1][index] = ch;
    }
    for index in 0..count {
        let x = axis + index * 2;
        if x >= total {
            continue;
        }
        // Walk the stack from the bottom, giving each series the rows its share covers.
        let mut filled = 0;
        for (series_index, item) in series.iter().enumerate() {
            let value = item.points[index];
            if value <= 0.0 {
                continue;
            }
            let share = (value / high * (rows - 1) as f64).round() as usize;
            let glyph = glyphs[series_index % glyphs.len()];
            for _ in 0..share {
                if filled >= rows - 1 {
                    break;
                }
                grid[rows - 1 - filled][x] = glyph;
                filled += 1;
            }
        }
        // A non-zero total always shows at least one cell, so a small value is not invisible.
        if filled == 0 && totals[index] > 0.0 {
            grid[rows - 2][x] = glyphs[0];
        }
    }

    let chart = grid
        .into_iter()
        .map(|row| row.into_iter().collect::<String>().trim_end().to_owned())
        .collect::<Vec<_>>()
        .join("\n");
    if chart.len() > MAX_CELLS {
        return Err(ChartError::Limit);
    }
    Ok(chart)
}
