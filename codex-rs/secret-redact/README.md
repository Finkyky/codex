# codex-secret-redact

Finds credentials in text so a caller can mask them before the text leaves the machine.

A tool result, a log line, or a config dump can carry a token the person never meant to share. Once
it reaches a transcript it is in the conversation, in any export, and in whatever the model provider
keeps.

This crate answers one question: where in this text does a credential sit, and what kind is it? It
performs no I/O and holds no policy. A caller decides whether to mask, refuse, or only warn, and
what to put in place of a match.

```rust
use codex_secret_redact::{Options, redact};

let masked = redact("api_key = \"a1b2c3d4e5f6g7h8i9j0\"", &Options::default());
assert!(masked.contains("[REDACTED]"));
```

## What is recognised

| Kind | Shape |
| --- | --- |
| cloud access key | a provider prefix with a length floor (`AKIA…`, `ghp_…`, `glpat-…`, `xoxb-…`, `sk-…`, `AIza…`, …) |
| authorization header | an `Authorization`/`X-Api-Key` value, with its scheme word kept |
| private key | a `BEGIN … PRIVATE KEY` block, opening line to closing line |
| connection string | the password in `scheme://user:password@host` |
| named secret | a `name = value` pair whose name says secret and whose value looks like one |

## Detection is deliberately conservative

A false positive masks a harmless string and the person loses nothing. A false negative leaks a
credential. So where a shape is ambiguous this crate takes the narrower rule and leaves the text
alone rather than masking prose that happens to look like a token:

- `token_count = 5` and `max_tokens: 4096` stay readable: the value is a number, not a credential.
- `secret = "abc"` stays readable: a short word is not a credential.
- `secret_path = /etc/app/secret.pem` stays readable: a path is not a credential.
- `the password is stored in the keychain` stays readable: prose is not an assignment.
- `task-1234567890abcdefghij` stays readable: a prefix inside a longer word is not a key.
- A certificate block is left alone; only a private key is masked.

The one place this crate errs toward masking is a full-length example key: a documentation sample
that is the right shape and length is masked too, because telling a sample from a live key is not
possible from the text alone.

## Spans never overlap

A credential inside another credential is one finding, not two, and the wider span wins. Findings
are returned in order, so a caller can render them without re-sorting.

## Options

`Mask::Marker` writes `[REDACTED]`, which keeps the text readable. `Mask::Stars` writes one `*` per
byte, which keeps the length visible for a caller that needs to show a value was there.

`Options::skip` names kinds to leave alone, for a caller that knows a value is a fixture.

## Verification

Run `just test -p codex-secret-redact --lib`. Coverage includes every kind, the six shapes that must
stay silent, overlapping spans, and multibyte text so a mask never splits a character.
