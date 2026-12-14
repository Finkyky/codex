use super::ChartError;
use super::Series;
use super::bars;
use super::columns;
use super::sparkline;
use pretty_assertions::assert_eq;

fn series(name: &str, points: &[f64]) -> Series {
    Series::new(name, points.to_vec())
}

#[test]
fn sparkline_draws_one_row_per_series() {
    let chart = sparkline(
        &[
            series("cpu", &[1.0, 4.0, 9.0, 4.0, 1.0]),
            series("mem", &[2.0, 2.0]),
        ],
        /*width*/ 60,
    )
    .expect("chart");
    let rows = chart.lines().collect::<Vec<_>>();
    assert_eq!(rows.len(), 2);
    assert!(rows[0].starts_with("cpu "), "{:?}", rows[0]);
    assert!(rows[1].starts_with("mem "), "{:?}", rows[1]);
    // A rising-then-falling shape shows its peak in the middle.
    assert!(rows[0].contains('█'), "{:?}", rows[0]);
    // Names are padded to a common width so the sparklines line up.
    assert_eq!(
        rows[0].find('▁').or(rows[0].find('█')),
        rows[1].find('▁').or(rows[1].find('█'))
    );
}

#[test]
fn sparkline_samples_long_series_to_fit() {
    let points = (0..500).map(|index| index as f64).collect::<Vec<_>>();
    let chart = sparkline(&[series("n", &points)], /*width*/ 40).expect("chart");
    // The sparkline body is bounded by the budget, however long the input.
    let body = chart.split(' ').nth(1).expect("body");
    assert!(body.chars().count() <= 40, "{:?}", chart);
    assert!(body.chars().count() > 1, "{:?}", chart);
}

#[test]
fn sparkline_flat_series_stays_on_the_bottom_row() {
    let chart = sparkline(&[series("flat", &[7.0, 7.0, 7.0])], /*width*/ 40).expect("chart");
    assert!(chart.contains('▁'), "{:?}", chart);
    assert!(!chart.contains('█'), "{:?}", chart);
}

#[test]
fn sparkline_rejects_unusable_input() {
    assert_eq!(sparkline(&[], /*width*/ 40), Err(ChartError::Empty));
    assert_eq!(
        sparkline(&[series("empty", &[])], /*width*/ 40),
        Err(ChartError::Empty)
    );
    assert_eq!(
        sparkline(&[series("nan", &[f64::NAN])], /*width*/ 40),
        Err(ChartError::NotFinite)
    );
    assert_eq!(
        sparkline(&[series("inf", &[f64::INFINITY])], /*width*/ 40),
        Err(ChartError::NotFinite)
    );
    // Too narrow for even the name and range.
    assert_eq!(
        sparkline(&[series("a_very_long_name", &[1.0, 2.0])], /*width*/ 4),
        Err(ChartError::TooWide)
    );
}

#[test]
fn bars_label_each_category_and_value() {
    let categories = ["alpha", "beta", "gamma"]
        .iter()
        .map(|name| (*name).to_owned())
        .collect::<Vec<_>>();
    let chart = bars(
        &categories,
        &[series("calls", &[3.0, 7.0, 1.0])],
        /*width*/ 60,
        /*height*/ 6,
    )
    .expect("chart");
    let rows = chart.lines().collect::<Vec<_>>();
    assert!(rows.len() >= 4, "{chart}");
    for category in ["alpha", "beta", "gamma"] {
        assert!(chart.contains(category), "missing {category} in {chart}");
    }
    // Values sit above their bars.
    for value in ["3", "7", "1"] {
        assert!(chart.contains(value), "missing {value} in {chart}");
    }
    assert!(chart.contains('█'), "{chart}");
}

#[test]
fn bars_draws_a_second_series_beside_the_first() {
    let categories = ["a", "b"]
        .iter()
        .map(|name| (*name).to_owned())
        .collect::<Vec<_>>();
    let chart = bars(
        &categories,
        &[series("x", &[1.0, 2.0]), series("y", &[2.0, 1.0])],
        /*width*/ 40,
        /*height*/ 5,
    )
    .expect("chart");
    assert!(chart.contains('█'), "{chart}");
    assert!(chart.contains('▒'), "{chart}");
}

#[test]
fn bars_reject_mismatched_and_oversized_input() {
    let categories = ["a", "b"]
        .iter()
        .map(|name| (*name).to_owned())
        .collect::<Vec<_>>();
    assert_eq!(
        bars(
            &[],
            &[series("x", &[1.0])],
            /*width*/ 40,
            /*height*/ 5
        ),
        Err(ChartError::Empty)
    );
    assert_eq!(
        bars(
            &categories,
            &[series("x", &[1.0, 2.0, 3.0])],
            /*width*/ 40,
            /*height*/ 5
        ),
        Err(ChartError::Empty)
    );
    assert_eq!(
        bars(
            &categories,
            &[series("x", &[1.0, 2.0])],
            /*width*/ 2,
            /*height*/ 5
        ),
        Err(ChartError::TooWide)
    );
}

#[test]
fn columns_stack_series_in_order() {
    let chart = columns(
        &[
            series("read", &[2.0, 3.0, 1.0]),
            series("write", &[1.0, 1.0, 4.0]),
        ],
        /*width*/ 40,
        /*height*/ 6,
    )
    .expect("chart");
    assert!(chart.contains('█'), "{chart}");
    assert!(chart.contains('▓'), "{chart}");
    // The axis top is the tallest stack, not the tallest single value.
    assert!(chart.starts_with('5'), "{chart}");
}

#[test]
fn columns_reject_negative_and_ragged_input() {
    assert_eq!(
        columns(
            &[series("x", &[-1.0])],
            /*width*/ 40,
            /*height*/ 6
        ),
        Err(ChartError::NotFinite)
    );
    assert_eq!(
        columns(
            &[series("x", &[1.0, 2.0]), series("y", &[1.0])],
            /*width*/ 40,
            /*height*/ 6
        ),
        Err(ChartError::Empty)
    );
    assert_eq!(
        columns(&[], /*width*/ 40, /*height*/ 6),
        Err(ChartError::Empty)
    );
}

#[test]
fn charts_never_exceed_the_width_budget() {
    let data = [series("one", &[1.0, 2.0, 3.0, 4.0, 5.0])];
    for width in [20, 40, 80] {
        let chart = sparkline(&data, width).expect("chart");
        for line in chart.lines() {
            assert!(
                unicode_width::UnicodeWidthStr::width(line) <= width,
                "{width}: {line:?}"
            );
        }
    }
}
