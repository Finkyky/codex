# codex-workflow

Runs a set of agent steps in dependency order, and lets a failed run resume without redoing work.

A turn can need several agents: one to read the tests, one to read the code, one to write the fix, one
to review it. Today each is spawned by hand, and when the third fails the first two run again on the
next attempt, spending the same tokens for the same answer.

This crate holds the plan and the run state. It performs no I/O and spawns nothing: a caller asks
what is ready, runs it, and reports the outcome back. That keeps the ordering rules testable and lets
a caller drive the work however its own executor works.

```rust
use codex_workflow::{Outcome, Plan, State, Step};

let plan = Plan::new(vec![
    Step::new("read"),
    Step::new("write").after("read"),
    Step::new("review").after("write"),
])?;

let mut state = State::new(plan);
for ready in state.ready() {
    let result = run_agent(&ready.name);
    state.record(&ready.name, result)?;
}
```

## What a run guarantees

**A step runs only after every dependency completed.** A step whose dependency failed is `Blocked`,
and nothing else is: independent work still finishes.

**A finished step is never run twice.** A resumed run serves its result from the journal, which is the
whole point — the second attempt costs only what actually failed.

**A stopped step does run again.** Stopping says nothing about the work, so `Outcome::Stopped` is
deliberately not final.

**A plan is checked once.** An unknown dependency, a duplicate name, or a cycle is refused when the
plan is built, so a run never has to ask whether the graph is valid. A cycle names the steps on it
rather than the whole graph, so the message is actionable.

**A step cannot be reported twice, or reported when it does not exist.** That catches a caller that
ran work out of order, which is the failure mode that silently corrupts a journal.

## Statuses

| Status | Meaning |
| --- | --- |
| `Ready` | every dependency completed; run it now |
| `Waiting` | a dependency has not finished |
| `Blocked` | a dependency failed |
| `Done` | has a final outcome; a resume serves it |
| `Stopped` | was stopped and has not been run again |

## Verification

Run `just test -p codex-workflow --lib`. Coverage includes a chain, two independent branches where
one failure does not block the other, a diamond that releases its join only when both sides finish, a
resume that serves finished steps, a stopped step running again, and every refusal: unknown
dependency, duplicate name, cycle, self-dependency, double report.
