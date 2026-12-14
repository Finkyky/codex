//! A vertical bar chart for one value per named category.

use super::ChartError;
use super::MAX_CATEGORIES;
use super::MAX_CELLS;
use super::Series;
use super::numbers;
use unicode_width::UnicodeWidthStr;

/// Draw one bar per category, with the value above each bar and the category name below it.
///
/// `categories` names the bars and must have one entry per point in every series. A second series
/// is drawn beside the first so two measures can be compared per category.
///
/// The value label sits on its own row above the plot, so it never covers a bar. Each category
/// gets a slot wide enough for the widest label and name it holds.
pub fn bars(
    categories: &[String],
    series: &[Series],
    width: usize,
    height: usize,
) -> Result<String, ChartError> {
    super::validate(series)?;
    if categories.is_empty() {
        return Err(ChartError::Empty);
    }
    if categories.len() > MAX_CATEGORIES {
        return Err(ChartError::Limit);
    }
    if series.len() > 2 {
        return Err(ChartError::Limit);
    }
    let count = categories.len();
    if series.iter().any(|item| item.points.len() != count) {
        return Err(ChartError::Empty);
    }
    let (low, high) = numbers::extent(series).unwrap_or((0.0, 0.0));
    let rows = height.max(2);
    let bars_wide = series.len();

    // A slot holds every bar of one category plus one label column per series.
    let mut slot = bars_wide;
    for index in 0..count {
        let value_width = series
            .iter()
            .map(|item| numbers::label(item.points[index]).width())
            .max()
            .unwrap_or(1);
        slot = slot.max(value_width).max(categories[index].width());
    }
    // With two series, each label needs its own column so the pair never reads as one number.
    let label_span = if bars_wide > 1 {
        series
            .iter()
            .map(|item| {
                item.points
                    .iter()
                    .map(|value| numbers::label(*value).width())
                    .max()
                    .unwrap_or(1)
            })
            .sum::<usize>()
            + bars_wide
            - 1
    } else {
        0
    };
    slot = slot.max(label_span);
    let axis = numbers::label_width(low, high) + 1;
    let total = axis + count * (slot + 1);
    if total > width {
        return Err(ChartError::TooWide);
    }

    // Rows: one for the top axis label, one for the value labels, `rows` for the plot, one for
    // the bottom axis label, one for the category names.
    let label_row = 1;
    let plot_top = label_row + 1;
    let plot_bottom = plot_top + rows - 1;
    let mut grid = vec![vec![' '; total]; plot_bottom + 3];

    for (index, ch) in numbers::label(high).chars().enumerate() {
        grid[0][index] = ch;
    }
    for (index, ch) in numbers::label(low).chars().enumerate() {
        grid[plot_bottom][index] = ch;
    }

    for index in 0..count {
        let column = axis + index * (slot + 1);
        for (series_index, item) in series.iter().enumerate() {
            let value = item.points[index];
            let filled = numbers::level(value, low, high, rows) + 1;
            // Each series keeps its own column so two bars never overlap.
            let x = column + series_index * 2;
            if x >= total {
                continue;
            }
            for row in 0..filled {
                let y = plot_bottom.saturating_sub(row);
                if y >= plot_top {
                    grid[y][x] = if series_index == 0 { '█' } else { '▒' };
                }
            }
            let text = numbers::label(value);
            // With one series the label centres over its bar. With two, only the first series is
            // labelled: two numbers per slot read as one number however they are placed.
            if series.len() == 1 || series_index == 0 {
                let offset = text.width().saturating_sub(1) / 2;
                for (offset_x, ch) in text.chars().enumerate() {
                    let target = (x + offset_x).saturating_sub(offset.min(x));
                    if target < total {
                        grid[label_row][target] = ch;
                    }
                }
            }
        }
        for (offset_x, ch) in categories[index].chars().enumerate() {
            let target = column + offset_x;
            if target < total {
                grid[plot_bottom + 2][target] = ch;
            }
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
