use super::Interval;
use super::LoopError;
use super::LoopId;
use super::Loops;
use super::ScheduleError;
use pretty_assertions::assert_eq;

#[test]
fn an_interval_must_be_longer_than_zero() {
    assert_eq!(Interval::from_seconds(0), Err(ScheduleError::Zero));
    assert!(Interval::from_seconds(1).is_ok());
}

#[test]
fn an_interval_longer_than_a_day_is_refused() {
    // A loop lives only as long as the session, so an interval longer than a day cannot fire twice.
    assert_eq!(
        Interval::from_seconds(24 * 60 * 60 + 1),
        Err(ScheduleError::TooLong)
    );
    assert!(Interval::from_seconds(24 * 60 * 60).is_ok());
}

#[test]
fn an_interval_reads_back_in_seconds_and_minutes() {
    let interval = Interval::from_minutes(5).expect("valid");
    assert_eq!(interval.seconds(), 300);
    assert_eq!(interval.minutes(), 5);
    assert_eq!(interval.label(), "5m");
}

#[test]
fn a_short_interval_labels_in_seconds() {
    let interval = Interval::from_seconds(90).expect("valid");
    assert_eq!(interval.label(), "90s");
}

#[test]
fn a_loop_starts_with_nothing_fired() {
    let mut loops = Loops::new();
    let id = loops
        .start(
            "run the tests",
            Interval::from_minutes(5).expect("valid"),
            None,
        )
        .expect("start");
    let item = loops.get(id).expect("loop");
    assert_eq!(item.fired(), 0);
    assert_eq!(item.prompt(), "run the tests");
    assert!(item.can_fire());
    assert!(!item.is_ended());
    assert_eq!(item.remaining(), None);
}

#[test]
fn a_loop_fires_and_counts() {
    let mut loops = Loops::new();
    let id = loops
        .start("poll", Interval::from_minutes(1).expect("valid"), None)
        .expect("start");
    loops.fire(id).expect("fire");
    loops.fire(id).expect("fire");
    assert_eq!(loops.get(id).expect("loop").fired(), 2);
}

#[test]
fn a_bounded_loop_ends_after_its_last_fire() {
    let mut loops = Loops::new();
    let id = loops
        .start("check", Interval::from_minutes(1).expect("valid"), Some(2))
        .expect("start");
    loops.fire(id).expect("first");
    loops.fire(id).expect("second");
    let item = loops.get(id).expect("loop");
    assert_eq!(item.fired(), 2);
    assert_eq!(item.remaining(), Some(0));
    assert!(item.is_ended());
    assert!(!item.can_fire());
    // A third fire is refused rather than silently ignored.
    let error = loops.fire(id).expect_err("must refuse");
    assert!(matches!(error, LoopError::Exhausted { .. }), "{error:?}");
}

#[test]
fn a_stopped_loop_does_not_fire_again() {
    let mut loops = Loops::new();
    let id = loops
        .start("watch", Interval::from_minutes(1).expect("valid"), None)
        .expect("start");
    loops.stop(id).expect("stop");
    let item = loops.get(id).expect("loop");
    assert!(item.is_ended());
    let error = loops.fire(id).expect_err("must refuse");
    assert!(matches!(error, LoopError::Ended { .. }), "{error:?}");
}

#[test]
fn a_loop_that_may_never_fire_is_refused() {
    let mut loops = Loops::new();
    let error = loops
        .start("never", Interval::from_minutes(1).expect("valid"), Some(0))
        .expect_err("must refuse");
    assert!(matches!(error, LoopError::Exhausted { .. }), "{error:?}");
    assert!(loops.is_empty());
}

#[test]
fn an_unknown_loop_cannot_fire() {
    let mut loops = Loops::new();
    let error = loops.fire(LoopId(99)).expect_err("must refuse");
    assert!(matches!(error, LoopError::UnknownLoop { .. }), "{error:?}");
}

#[test]
fn active_loops_leave_out_the_ended_ones() {
    let mut loops = Loops::new();
    let first = loops
        .start("a", Interval::from_minutes(1).expect("valid"), None)
        .expect("start");
    let second = loops
        .start("b", Interval::from_minutes(1).expect("valid"), None)
        .expect("start");
    loops.stop(first).expect("stop");
    let active = loops.active();
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].id(), second);
    // Both are still listed, so a person can see what ran.
    assert_eq!(loops.all().len(), 2);
    assert_eq!(loops.len(), 2);
}

#[test]
fn stopping_every_loop_ends_them_all() {
    let mut loops = Loops::new();
    loops
        .start("a", Interval::from_minutes(1).expect("valid"), None)
        .expect("start");
    loops
        .start("b", Interval::from_minutes(1).expect("valid"), None)
        .expect("start");
    loops.stop_all();
    assert!(loops.active().is_empty());
    assert_eq!(loops.len(), 2);
}

#[test]
fn a_loop_can_be_forgotten() {
    let mut loops = Loops::new();
    let id = loops
        .start("a", Interval::from_minutes(1).expect("valid"), None)
        .expect("start");
    loops.remove(id).expect("remove");
    assert!(loops.is_empty());
    assert!(loops.get(id).is_none());
}

#[test]
fn loops_keep_the_order_they_started_in() {
    let mut loops = Loops::new();
    let first = loops
        .start("a", Interval::from_minutes(1).expect("valid"), None)
        .expect("start");
    let second = loops
        .start("b", Interval::from_minutes(1).expect("valid"), None)
        .expect("start");
    let ids = loops
        .all()
        .into_iter()
        .map(|item| item.id())
        .collect::<Vec<_>>();
    assert_eq!(ids, vec![first, second]);
}

#[test]
fn a_bounded_loop_reports_how_many_are_left() {
    let mut loops = Loops::new();
    let id = loops
        .start("a", Interval::from_minutes(1).expect("valid"), Some(3))
        .expect("start");
    assert_eq!(loops.get(id).expect("loop").remaining(), Some(3));
    loops.fire(id).expect("fire");
    assert_eq!(loops.get(id).expect("loop").remaining(), Some(2));
}

#[test]
fn an_empty_set_has_no_active_loops() {
    let loops = Loops::new();
    assert!(loops.is_empty());
    assert!(loops.active().is_empty());
    assert!(loops.all().is_empty());
}
