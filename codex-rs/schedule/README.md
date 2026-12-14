# codex-schedule

Repeats a prompt on a timer for as long as the session is open.

Some work is a loop: poll a build, watch a log, re-run the tests until they pass. Typing the same
prompt again every few minutes is the wrong interface for that.

This crate holds the schedule and answers one question: when does this loop fire next? It performs no
I/O and owns no timer: a caller asks for the next instant, sleeps until then, and reports back. That
keeps the arithmetic testable and lets a caller drive it from whatever clock it already has.

```rust
use codex_schedule::{Interval, Loops};

let mut loops = Loops::new();
let id = loops.start("run the tests", Interval::from_minutes(5)?, /*max_fires*/ None)?;

// …five minutes later…
loops.fire(id)?;
```

## A loop lives only as long as the session

Nothing is written to disk, and a restart does not bring a loop back. That is the point of a loop
rather than a scheduled task: it is a thing you ask for while you are watching, and it ends when the
session does. `stop_all` is what a session calls on the way out.

## Details that matter

- **An interval of zero is refused.** It would fire forever without waiting.
- **An interval longer than a day is refused.** A loop lives only as long as the session, so an
  interval longer than that cannot fire twice in any session that would still be open. Refusing it is
  clearer than accepting a loop that will never run.
- **A bounded loop ends after its last fire.** `Some(n)` means n fires; a further fire is refused
  rather than silently ignored, so a caller cannot spin.
- **`Some(0)` is refused.** A loop that may never fire is a mistake, not a schedule.
- **A stopped loop does not fire again.** Stopping is final, and an ended loop stays in the set so a
  person can still see what ran.
- **A stopped loop is not removed.** `active` leaves it out; `all` still lists it. Forgetting a loop
  is a separate call, so the record of what ran survives.

## Verification

Run `just test -p codex-schedule --lib`. Coverage includes the interval bounds, a bounded loop ending
after its last fire, a stopped loop refusing to fire, an unknown loop, `Some(0)`, the active/all
split, `stop_all`, forgetting a loop, and the order loops started in.
