# codex-diff-summary

Summarises a unified diff: which files changed, how much, and what kind of change it was.

A turn can touch thirty files. The diff itself is what a reviewer reads, but before reading it they
want the shape: how many files, how many lines, which ones are new, which are gone, and where the
bulk of the change sits.

This crate reads a unified diff and answers that. It performs no I/O and runs no `git`: a caller hands
it the diff text it already has. That keeps the summary testable and lets a caller use it on a diff
from anywhere.

```rust
use codex_diff_summary::{render, summary};

let s = summary(&diff);
println!("{}", render(&s, /*width*/ 80));
```

```text
2 files changed, 4 insertions(+), 2 deletions(-)
  M src/main.rs     +2     -1
  A src/new_file.rs +2     -0
```

## What is counted

| Kind | How it is recognised |
| --- | --- |
| `Added` | `new file mode`, or `--- /dev/null` |
| `Deleted` | `deleted file mode`, or `+++ /dev/null` |
| `Renamed` | `rename from` / `rename to`, keeping both paths |
| `Modified` | anything else |

A binary file is marked, and carries zero line counts because it has none.

## Details that matter

- **Counts come from the body, not the hunk headers.** A truncated diff has headers that promise more
  than the body delivers, and a summary that repeats the promise is wrong.
- **A file with no hunks still appears.** A pure rename or a mode change touched the file, and the
  reviewer needs to know.
- **A path with spaces is read whole**, because the two sides of `diff --git` are split on the ` b/`
  marker rather than on whitespace.
- **`by_size` orders largest first, then by path**, so the bulk of the change leads and equal sizes do
  not shuffle between runs.
- **`render` shortens a deep path from the left**, keeping the file name whole, so the counts never
  get pushed off the line.

## Verification

Run `just test -p codex-diff-summary --lib`. Coverage includes each kind, a binary file, a truncated
diff, a path with spaces, an empty diff, the size ordering with its tie-break, and the rendered
width.
