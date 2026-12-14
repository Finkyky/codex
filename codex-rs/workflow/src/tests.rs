use super::Journal;
use super::Outcome;
use super::Plan;
use super::State;
use super::Status;
use super::Step;
use super::WorkflowError;
use pretty_assertions::assert_eq;

fn plan(steps: Vec<Step>) -> Plan {
    Plan::new(steps).expect("valid plan")
}

/// read → write → review, the shape a real turn takes.
fn chain() -> Plan {
    plan(vec![
        Step::new("read"),
        Step::new("write").after("read"),
        Step::new("review").after("write"),
    ])
}

#[test]
fn a_plan_with_no_dependencies_starts_ready() {
    let state = State::new(plan(vec![Step::new("a"), Step::new("b")]));
    assert_eq!(state.status("a"), Some(Status::Ready));
    assert_eq!(state.status("b"), Some(Status::Ready));
    assert_eq!(state.ready().len(), 2);
}

#[test]
fn a_dependent_step_waits_for_its_dependency() {
    let state = State::new(chain());
    assert_eq!(state.status("read"), Some(Status::Ready));
    assert_eq!(state.status("write"), Some(Status::Waiting));
    assert_eq!(state.status("review"), Some(Status::Waiting));
    assert_eq!(state.ready().len(), 1);
}

#[test]
fn completing_a_step_releases_the_next_one() {
    let mut state = State::new(chain());
    state
        .record("read", Outcome::Completed("tests".into()))
        .expect("record");
    assert_eq!(state.status("read"), Some(Status::Done));
    assert_eq!(state.status("write"), Some(Status::Ready));
    assert_eq!(state.status("review"), Some(Status::Waiting));
}

#[test]
fn a_failure_blocks_dependents_and_nothing_else() {
    // Two independent branches; one fails and must not block the other.
    let state_plan = plan(vec![
        Step::new("a"),
        Step::new("a_child").after("a"),
        Step::new("b"),
        Step::new("b_child").after("b"),
    ]);
    let mut state = State::new(state_plan);
    state
        .record("a", Outcome::Failed("boom".into()))
        .expect("record a");
    state
        .record("b", Outcome::Completed("ok".into()))
        .expect("record b");

    assert_eq!(state.status("a_child"), Some(Status::Blocked));
    assert_eq!(state.status("b_child"), Some(Status::Ready));
    assert_eq!(state.blocked(), vec!["a_child"]);
    assert!(state.has_failure());
}

#[test]
fn a_resumed_run_serves_finished_steps_instead_of_rerunning_them() {
    let mut journal = Journal::new();
    journal.record("read", Outcome::Completed("tests".into()));
    journal.record("write", Outcome::Failed("compile error".into()));

    let state = State::resume(chain(), journal);
    // The finished step is not offered again.
    assert_eq!(state.status("read"), Some(Status::Done));
    assert!(!state.ready().iter().any(|ready| ready.name == "read"));
    // The failed step is not final in the sense of "done", but it is final for a resume: it must be
    // run again, so it is not Done and its dependent is blocked.
    assert_eq!(state.status("review"), Some(Status::Blocked));
}

#[test]
fn a_stopped_step_runs_again_on_resume() {
    let mut journal = Journal::new();
    journal.record("read", Outcome::Stopped);
    let state = State::resume(chain(), journal);
    // Stopping says nothing about the work, so the step is not final.
    assert_eq!(state.status("read"), Some(Status::Stopped));
    assert!(!state.journal().is_final("read"));
}

#[test]
fn a_plan_refuses_an_unknown_dependency() {
    let error = Plan::new(vec![Step::new("a").after("missing")]).expect_err("must refuse");
    assert!(
        matches!(error, WorkflowError::UnknownDependency { .. }),
        "{error:?}"
    );
}

#[test]
fn a_plan_refuses_a_duplicate_name() {
    let error = Plan::new(vec![Step::new("a"), Step::new("a")]).expect_err("must refuse");
    assert!(
        matches!(error, WorkflowError::DuplicateStep { .. }),
        "{error:?}"
    );
}

#[test]
fn a_plan_refuses_a_cycle() {
    let error = Plan::new(vec![
        Step::new("a").after("c"),
        Step::new("b").after("a"),
        Step::new("c").after("b"),
    ])
    .expect_err("must refuse");
    assert!(matches!(error, WorkflowError::Cycle { .. }), "{error:?}");
}

#[test]
fn a_self_dependency_is_a_cycle() {
    let error = Plan::new(vec![Step::new("a").after("a")]).expect_err("must refuse");
    assert!(matches!(error, WorkflowError::Cycle { .. }), "{error:?}");
}

#[test]
fn a_step_cannot_be_reported_twice() {
    let mut state = State::new(chain());
    state
        .record("read", Outcome::Completed("x".into()))
        .expect("first");
    let error = state
        .record("read", Outcome::Completed("y".into()))
        .expect_err("must refuse");
    assert!(
        matches!(error, WorkflowError::AlreadyFinished { .. }),
        "{error:?}"
    );
}

#[test]
fn an_unknown_step_cannot_be_reported() {
    let mut state = State::new(chain());
    let error = state
        .record("nope", Outcome::Completed("x".into()))
        .expect_err("must refuse");
    assert!(matches!(error, WorkflowError::NotReady { .. }), "{error:?}");
}

#[test]
fn a_run_finishes_when_every_step_is_final() {
    let mut state = State::new(chain());
    assert!(!state.is_finished());
    state
        .record("read", Outcome::Completed("a".into()))
        .expect("read");
    state
        .record("write", Outcome::Completed("b".into()))
        .expect("write");
    state
        .record("review", Outcome::Completed("c".into()))
        .expect("review");
    assert!(state.is_finished());
    assert!(state.ready().is_empty());
    assert!(!state.has_failure());
}

#[test]
fn a_diamond_runs_in_dependency_order() {
    // a → (b, c) → d
    let mut state = State::new(plan(vec![
        Step::new("a"),
        Step::new("b").after("a"),
        Step::new("c").after("a"),
        Step::new("d").after("b").after("c"),
    ]));
    state
        .record("a", Outcome::Completed("a".into()))
        .expect("a");
    // Both middle steps are ready at once.
    let ready = state
        .ready()
        .into_iter()
        .map(|ready| ready.name)
        .collect::<Vec<_>>();
    assert_eq!(ready, vec!["b", "c"]);
    // d waits for both.
    assert_eq!(state.status("d"), Some(Status::Waiting));
    state
        .record("b", Outcome::Completed("b".into()))
        .expect("b");
    assert_eq!(state.status("d"), Some(Status::Waiting));
    state
        .record("c", Outcome::Completed("c".into()))
        .expect("c");
    assert_eq!(state.status("d"), Some(Status::Ready));
}

#[test]
fn the_journal_lists_what_finished() {
    let mut journal = Journal::new();
    journal.record("a", Outcome::Completed("x".into()));
    journal.record("b", Outcome::Failed("y".into()));
    journal.record("c", Outcome::Stopped);
    assert_eq!(journal.len(), 2);
    assert_eq!(journal.finished(), vec!["a", "b"]);
    assert!(journal.is_completed("a"));
    assert!(!journal.is_completed("b"));
    assert!(!journal.is_final("c"));
}

#[test]
fn an_empty_plan_is_finished_immediately() {
    let state = State::new(plan(vec![]));
    assert!(state.is_finished());
    assert!(state.ready().is_empty());
    assert!(state.plan().is_empty());
}
