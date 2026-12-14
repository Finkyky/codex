# codex-checkpoint

Records what a turn changed on disk, so the change can be undone.

A turn edits files. When the result is wrong, the person wants to go back to how the tree looked
before it started, without losing the work of later turns and without a `git` command that also
touches changes the turn never made.

This crate keeps that record. Before a tool writes a file, the caller hands the path and its current
contents to `Checkpoint::capture`; afterwards `Checkpoint::restore` puts the tree back the way it was.

It performs no I/O of its own beyond what the caller asks for: a snapshot is a value the caller
holds, so a caller can keep it in memory, write it to disk, or drop it.

```rust
use codex_checkpoint::{Checkpoint, Scope};

let scope = Scope::new("/repo");
let mut checkpoint = Checkpoint::new();

// Before the turn writes anything.
checkpoint.capture_from_disk(&scope, "src/main.rs")?;

// …the turn edits files…

let restored = checkpoint.restore(&scope);
if !restored.is_complete() {
    for failure in &restored.failed {
        eprintln!("{failure}");
    }
}
```

## What a restore means

| Before the turn | After the turn | A restore |
| --- | --- | --- |
| the file existed | the file was edited | puts the old bytes back |
| the file existed | the file was deleted | puts the file back |
| the file did not exist | the file was created | removes the file |

The third row is the difference between "undo the turn" and "revert the diff": a file the turn
created is part of the turn.

## Details that matter

- **A path is captured once.** A second capture of the same path is ignored, because the first one is
  the state before the turn and a later one would be the state after an edit.
- **A path outside the workspace is refused.** A restore that reaches outside the tree the person
  approved is worse than a failed undo. The check is on the resolved path, so `..` cannot walk out.
- **A path that climbs out and back in is allowed.** `sub/../inside.txt` is inside the tree, and
  refusing it would make a legitimate tool call fail.
- **A restore reports what it did.** `Restored` names the paths put back and the paths that could not
  be, so a caller tells a person exactly what happened instead of reporting a bare failure. A partial
  restore is reported, never hidden.
- **A missing directory is recreated.** A file the turn created may sit in a directory the turn also
  created, and a restore has to put both back.
- **Removing a file that is already gone is not a failure.** That is the state a restore wants.

## Verification

Run `just test -p codex-checkpoint --lib`. Coverage includes each row of the table above, the
capture-once rule, a path outside the scope, a `..` that escapes and one that does not, an absolute
path inside the scope, a snapshot's contents, a recreated directory, and an absent entry that is
already gone.
