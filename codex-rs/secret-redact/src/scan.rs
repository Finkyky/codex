//! The scan itself: find credential spans in text, and replace them.

use crate::Kind;
use crate::Options;
use crate::kinds;

/// One credential found in the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// Byte offset where the credential starts.
    pub start: usize,
    /// Byte offset where it ends, exclusive.
    pub end: usize,
    pub kind: Kind,
}

/// Find every credential in `text`, in order, without overlapping.
pub fn find(text: &str) -> Vec<Finding> {
    let mut found = Vec::new();
    found.extend(private_keys(text));
    found.extend(auth_headers(text));
    found.extend(cloud_keys(text));
    found.extend(connection_strings(text));
    found.extend(named_secrets(text));
    // A span inside a span is one credential, not two.
    found.sort_by_key(|finding| (finding.start, finding.end));
    let mut merged: Vec<Finding> = Vec::with_capacity(found.len());
    for finding in found {
        match merged.last_mut() {
            Some(last) if finding.start < last.end => {
                // Keep the wider span and the more specific kind.
                if finding.end > last.end {
                    last.end = finding.end;
                }
            }
            _ => merged.push(finding),
        }
    }
    merged
}

/// Replace every credential in `text` with the mask.
pub fn redact(text: &str, options: &Options) -> String {
    let findings = find(text);
    if findings.is_empty() {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len());
    let mut cursor = 0;
    for finding in findings {
        if options.skip.contains(&finding.kind) {
            continue;
        }
        if finding.start < cursor {
            continue;
        }
        out.push_str(&text[cursor..finding.start]);
        out.push_str(&options.mask.render(finding.end - finding.start));
        cursor = finding.end;
    }
    out.push_str(&text[cursor..]);
    out
}

/// A PEM private key block, from its opening line to its closing line.
fn private_keys(text: &str) -> Vec<Finding> {
    const OPEN: &str = "-----BEGIN";
    const CLOSE: &str = "-----END";
    let mut found = Vec::new();
    let mut cursor = 0;
    while let Some(open_at) = text[cursor..].find(OPEN) {
        let start = cursor + open_at;
        // The opening line must name a private key, so a certificate is left alone.
        let Some(line_end) = text[start..].find('\n') else {
            break;
        };
        let header = &text[start..start + line_end];
        if !header.to_ascii_uppercase().contains("PRIVATE KEY") {
            cursor = start + OPEN.len();
            continue;
        }
        // The block ends at the matching END line, or at the end of the text.
        let end = text[start..]
            .find(CLOSE)
            .and_then(|close_at| {
                let close_start = start + close_at;
                text[close_start..]
                    .find('\n')
                    .map(|line_end| close_start + line_end)
            })
            .unwrap_or(text.len());
        found.push(Finding {
            start,
            end,
            kind: Kind::PrivateKey,
        });
        cursor = end.max(start + OPEN.len());
    }
    found
}

/// An authorization header's value, and any `Bearer`/`Basic` credential in free text.
fn auth_headers(text: &str) -> Vec<Finding> {
    let mut found = Vec::new();
    for line_start in line_starts(text) {
        let line = &text[line_start..];
        let line = line.split('\n').next().unwrap_or(line);
        let lower = line.to_ascii_lowercase();
        let Some(colon) = lower.find(':') else {
            continue;
        };
        let name = lower[..colon].trim();
        if !kinds::AUTH_HEADERS
            .iter()
            .any(|header| name.ends_with(header))
        {
            continue;
        }
        // The value starts after the colon and any scheme word.
        let value_start = colon + 1;
        let value = &line[value_start..];
        let trimmed = value.trim_start();
        let offset = value.len() - trimmed.len();
        let after_scheme = trimmed
            .split_once(' ')
            .filter(|(scheme, _)| {
                matches!(
                    scheme.to_ascii_lowercase().as_str(),
                    "bearer" | "basic" | "token" | "digest"
                )
            })
            .map(|(scheme, rest)| (scheme.len() + 1, rest))
            .unwrap_or((0, trimmed));
        let (scheme_len, credential) = after_scheme;
        let credential = credential.trim_end();
        if credential.len() < 8 {
            continue;
        }
        let start = line_start + value_start + offset + scheme_len;
        found.push(Finding {
            start,
            end: start + credential.len(),
            kind: Kind::AuthHeader,
        });
    }
    found
}

/// A cloud key with a prefix that only appears on a real one.
fn cloud_keys(text: &str) -> Vec<Finding> {
    let mut found = Vec::new();
    for (prefix, min_len) in kinds::CLOUD_PREFIXES {
        // `SK` alone is too common to match without a second signal.
        if *prefix == "SK" {
            continue;
        }
        let mut cursor = 0;
        while let Some(at) = text[cursor..].find(prefix) {
            let start = cursor + at;
            // A prefix inside a longer word is not a key.
            let before_ok = start == 0
                || !text[..start]
                    .chars()
                    .next_back()
                    .is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '_');
            if !before_ok {
                cursor = start + prefix.len();
                continue;
            }
            let body_start = start + prefix.len();
            let body = text[body_start..]
                .bytes()
                .take_while(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
                .count();
            if body >= *min_len {
                found.push(Finding {
                    start,
                    end: body_start + body,
                    kind: Kind::CloudKey,
                });
                cursor = body_start + body;
            } else {
                cursor = body_start;
            }
        }
    }
    found
}

/// A connection string with an embedded password: `scheme://user:password@host`.
fn connection_strings(text: &str) -> Vec<Finding> {
    let mut found = Vec::new();
    for scheme in ["://"] {
        let mut cursor = 0;
        while let Some(at) = text[cursor..].find(scheme) {
            let scheme_end = cursor + at + scheme.len();
            // The userinfo section runs to the first `@` before any `/`.
            let rest = &text[scheme_end..];
            let stop = rest
                .find(|ch: char| ch == '@' || ch == '/' || ch.is_whitespace())
                .unwrap_or(rest.len());
            if rest.as_bytes().get(stop) != Some(&b'@') {
                cursor = scheme_end;
                continue;
            }
            let userinfo = &rest[..stop];
            let Some(colon) = userinfo.find(':') else {
                cursor = scheme_end + stop;
                continue;
            };
            let password = &userinfo[colon + 1..];
            if password.is_empty() {
                cursor = scheme_end + stop;
                continue;
            }
            let start = scheme_end + colon + 1;
            found.push(Finding {
                start,
                end: start + password.len(),
                kind: Kind::ConnectionString,
            });
            cursor = scheme_end + stop;
        }
    }
    found
}

/// A `name = value` or `"name": "value"` pair whose name says it holds a secret.
fn named_secrets(text: &str) -> Vec<Finding> {
    let mut found = Vec::new();
    for line_start in line_starts(text) {
        let line = &text[line_start..];
        let line = line.split('\n').next().unwrap_or(line);
        let lower = line.to_ascii_lowercase();
        for name in kinds::SECRET_NAMES {
            let Some(at) = lower.find(name) else {
                continue;
            };
            // The name must be a whole word, not part of a longer identifier.
            let before_ok = at == 0
                || !lower[..at]
                    .chars()
                    .next_back()
                    .is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '_');
            if !before_ok {
                continue;
            }
            let after = &line[at + name.len()..];
            let Some((sep_len, value_at)) = separator(after) else {
                continue;
            };
            let value = &after[value_at..];
            let value = value
                .trim_start_matches(['"', '\'', '`'])
                .trim_end_matches(['"', '\'', '`', ',', ';', ')', '}']);
            let value = value.split_whitespace().next().unwrap_or(value);
            // A value that is clearly not a credential is left alone: a count, a path, a word.
            if !looks_secret(value) {
                continue;
            }
            let start = line_start + at + name.len() + sep_len;
            let start = start + (after[..value_at].len() - after[..value_at].trim_start().len());
            found.push(Finding {
                start,
                end: start + value.len(),
                kind: Kind::NamedSecret,
            });
            break;
        }
    }
    found
}

/// The separator between a name and its value, and how far past it the value starts.
fn separator(after: &str) -> Option<(usize, usize)> {
    let trimmed = after.trim_start();
    let skipped = after.len() - trimmed.len();
    for sep in ["=", ":", "=>"] {
        if let Some(rest) = trimmed.strip_prefix(sep) {
            let value_skipped = rest.len() - rest.trim_start().len();
            return Some((
                skipped + sep.len() + value_skipped,
                skipped + sep.len() + value_skipped,
            ));
        }
    }
    None
}

/// Whether a value looks like a credential rather than a count, a path, or a word.
///
/// The bar is length plus a mix of character classes. `token_count = 5` and `secret = "abc"` stay
/// readable; a 20-character random string does not.
fn looks_secret(value: &str) -> bool {
    if value.len() < 12 {
        return false;
    }
    // A path or a URL is not a credential.
    if value.starts_with('/') || value.starts_with("./") || value.starts_with("http") {
        return false;
    }
    let has_digit = value.bytes().any(|byte| byte.is_ascii_digit());
    let has_alpha = value.bytes().any(|byte| byte.is_ascii_alphabetic());
    // A long run of one case is a hash or a token; mixed case alone is often prose.
    has_digit && has_alpha
}

/// Byte offsets where each line starts.
fn line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for (index, byte) in text.bytes().enumerate() {
        if byte == b'\n' {
            starts.push(index + 1);
        }
    }
    starts
}
