//! The addresses that identify the signed-in account, and how to find them in text.

/// Addresses that identify the person using the tool.
///
/// An address counts in any case, and in percent-encoded form, because a URL or a header may carry
/// either. An empty set disables matching rather than matching everything.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Addresses {
    values: Vec<String>,
}

impl Addresses {
    /// Build the set from raw addresses, dropping blanks and duplicates.
    pub fn new<I, S>(values: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut values = values
            .into_iter()
            .map(Into::into)
            .map(|value| value.trim().to_ascii_lowercase())
            .filter(|value| !value.is_empty())
            .collect::<Vec<_>>();
        values.sort();
        values.dedup();
        Self { values }
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// The addresses, lowercased, in a stable order.
    pub fn values(&self) -> &[String] {
        &self.values
    }

    /// Whether `text` holds any of these addresses, in plain or percent-encoded form.
    pub fn found_in(&self, text: &str) -> Option<&str> {
        if self.values.is_empty() || text.is_empty() {
            return None;
        }
        let haystack = text.to_ascii_lowercase();
        self.values.iter().find_map(|value| {
            // The text may carry the address as written, or with `@` and `+` percent-encoded.
            if haystack.contains(value.as_str()) || haystack.contains(&percent_encode(value)) {
                Some(value.as_str())
            } else {
                None
            }
        })
    }
}

/// Percent-encode the characters an address can contain, so `@` becomes `%40`.
///
/// Only the characters that appear in an address are encoded, which keeps the scan cheap and the
/// result predictable. A caller that needs full RFC 3986 encoding should encode before calling.
fn percent_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'@' => out.push_str("%40"),
            b'+' => out.push_str("%2b"),
            _ => out.push(byte as char),
        }
    }
    out
}
