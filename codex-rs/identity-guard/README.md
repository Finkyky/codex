# codex-identity-guard

Detects an outbound tool call that would send the signed-in account's address as a client identity.

A tool call can carry the user's email address into a request that names who is calling: a
`User-Agent`, a `From` header, a `mailto=` parameter, or a site that takes an address by position.
That address then leaves the machine as the caller's identity, which the person did not ask for and
cannot see.

This crate answers one question: given a tool name, its input, and the addresses that identify the
account, does the call put one of those addresses beside a word that declares who is calling? It
performs no I/O and holds no policy of its own; a caller decides what to do with a finding.

```rust
use codex_identity_guard::{Addresses, Options, check};

let addresses = Addresses::new(["person@example.com"]);
let finding = check(
    "Bash",
    &serde_json::json!({ "command": "curl -A person@example.com https://api.example.com" }),
    &addresses,
    &Options::default(),
);
assert!(finding.is_some());
```

## What is read

| Tool family | What is inspected |
| --- | --- |
| shell (`Bash`, `exec_command`, `PowerShell`, `Monitor`, …) | the command line, plus the text of any script it names |
| write (`Write`, `Edit`, `apply_patch`, `NotebookEdit`) | the text being written, never the path |
| fetch (`WebFetch`) | the URL, which needs no second word |
| MCP (`mcp__*`) | the whole input, keys included |

A tool outside these families is not read, because its input shape is unknown. `Options` adds a
shell family by name, or skips one.

## What counts as declaring the caller

An address alone is harmless: it appears in a commit message, a config file, a test fixture. What
makes it leave as an identity is an address beside a word that names the caller:

- a user agent (`User-Agent`, `--user-agent`, `UA=`, `curl -A`, `wget -U`)
- an identity parameter (`set_identity`, `identity=`, `--identity`, `mailto=`)
- a `From` header
- a site that takes an address by position (`sec_edgar`, `edgartools`, `browse-edgar`, `sec.gov`)

The pair must be on the same line. Reading the address into a variable is not a send, and neither
is naming it in a commit message.

An address counts in any case, and with `@` or `+` percent-encoded.

## Deliberate silences

- A message, mail, draft, or calendar MCP tool is not read: its address is a recipient, not the
  caller.
- A script named on a command line is read only if it exists, one level deep, so a missing path
  costs nothing.
- An empty address set matches nothing, rather than matching everything.

## Verification

Run `just test -p codex-identity-guard --lib`. Coverage includes every marker family, the
percent-encoded form, the recipient exception, the path-versus-text distinction for writes, and the
cases that must stay silent.
