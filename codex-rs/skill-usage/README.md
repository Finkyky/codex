# codex-skill-usage

Measures what each loaded skill costs in context, and which ones never get used.

Every loaded skill puts its name and description into the prompt so the model knows it may ask for
one. That is a real cost paid on every turn, and it grows with the list: ten skills with a paragraph
each is a page of prompt spent before the person has asked anything.

This crate answers two questions: what does each skill cost, and which ones have never been invoked?
A caller decides what to do with the answer — prune, shorten a description, or leave it.

It performs no I/O. A caller hands it the skills it loaded and the count of times each was invoked,
which keeps the arithmetic testable and lets a caller read the counts from wherever it already records
them.

```rust
use codex_skill_usage::{Loaded, report, unused};

let loaded = vec![
    Loaded::new("review", "Check a diff for problems.").invoked(4),
    Loaded::new("deploy", "…a very long description…"),
];

let built = report(&loaded);
println!("{} chars / ~{} tokens on every turn", built.total_chars, built.total_tokens);
for item in unused(&loaded) {
    println!("{} costs {} chars and was never used", item.name, item.cost.chars);
}
```

## What the report gives you

| Field | Meaning |
| --- | --- |
| `items` | every skill, largest cost first |
| `total_chars` | what the list costs on every turn |
| `total_tokens` | the same, as an overestimate |
| `Item::is_unused` | never invoked in this session |
| `Item::chars_per_use` | cost divided by invocations, or `None` when unused |

## Details that matter

- **The token count rounds up.** A token is rarely one character, and the ratio depends on the text
  and the model. Counting one token per four characters is the usual rough figure for English, and
  rounding **up** means a cost is never understated. A caller that wants precision passes its own
  count instead.
- **Characters, not bytes.** Ten CJK characters is ten characters, not thirty bytes, so a
  non-English skill is not reported as three times its cost.
- **The largest cost comes first**, with the name as a tie-break. A skill with a huge description and
  no invocations is then the first thing a caller sees, which is the one worth acting on.
- **`chars_per_use` is `None` for an unused skill**, not infinite. Dividing by zero would make a sort
  meaningless; `None` says the question does not apply.
- **A cheap skill used often beats an expensive one used once.** That is the comparison
  `chars_per_use` exists to make.

## Verification

Run `just test -p codex-skill-usage --lib`. Coverage includes the cost arithmetic, the ordering and
its tie-break, the totals, the unused flag, `chars_per_use` for used and unused skills, an empty
list, and multibyte text counted by character.
