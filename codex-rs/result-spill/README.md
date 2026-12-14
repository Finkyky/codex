# codex-result-spill

Decides when a tool result is too large for the context, and shapes what the model sees instead.

A tool can return a hundred thousand characters: a log, a generated file, a search result set.
Sending all of it spends the context window on text nobody reads, and the next turn has less room
for the work.

This crate does the arithmetic and the shaping, and nothing else. It performs no I/O: a caller
writes the file and passes the path back in. That keeps the decision testable and lets a caller put
the file wherever its own storage lives.

```rust
use codex_result_spill::{Limits, Plan, plan};

match plan(&output, "/tmp/result.log", &Limits::default()) {
    Plan::Inline(text) => send(text),
    Plan::Spill { full, shaped } => {
        write("/tmp/result.log", full)?;
        send(shaped.text);
    }
}
```

## What the model sees

A spilled result keeps the head and the tail, because a log's first lines say what ran and its last
lines say how it ended:

```text
[result too large: 120000 characters, saved to /tmp/result.log]
[first 2000 characters]
…the start of the output…

[... 117000 characters omitted; read /tmp/result.log for the rest ...]

[last 1000 characters]
…the end of the output…
[read /tmp/result.log to see every character; it holds the result as the tool returned it]
```

The note sits on its own line, so it cannot be mistaken for the tool's own output.

## Defaults

| Limit | Default | Meaning |
| --- | --- | --- |
| `max_chars` | 50,000 | a longer result is spilled |
| `head_chars` | 2,000 | kept from the start |
| `tail_chars` | 1,000 | kept from the end |

A caller sets its own, so a tool that returns a structured payload can spill earlier than one that
returns a short diff.

## Details that matter

- **Characters, not bytes.** A limit is measured in characters, so a CJK result is not spilled at a
  third of the size a Latin one would be, and a cut never splits a character.
- **Head and tail never overlap.** A caller that asks for more than the text holds gets the text
  once, not twice.
- **A result at the limit passes through.** The comparison is strictly greater, so a caller's
  threshold means what it says.

## Verification

Run `just test -p codex-result-spill --lib`. Coverage includes the boundary at the limit, the head
and tail surviving the shape, the middle being absent, a 100,000-character result shaping to under
5,000, overlapping head and tail requests, and multibyte text.
