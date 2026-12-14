//! The shaped result a caller sends in place of the full text.

use crate::Limits;

/// The text a caller sends in place of a spilled result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spilled {
    /// The text to send to the model.
    pub text: String,
    /// The path the caller should write the full text to.
    pub path: String,
    /// How many characters were left out.
    pub omitted: usize,
    /// The total length of the original text, in characters.
    pub total: usize,
}

/// Build the shaped result: a header naming the file, the head, a note of what was skipped, the
/// tail, and a footer saying how to read the rest.
pub(super) fn shape(text: &str, path: &str, limits: &Limits) -> Spilled {
    let chars = text.chars().collect::<Vec<_>>();
    let total = chars.len();
    // A small result still spills when a caller asks for it, so the head and tail must not overlap.
    let head = limits.head_chars.min(total);
    let tail = limits.tail_chars.min(total.saturating_sub(head));
    let omitted = total.saturating_sub(head + tail);

    let head_text = chars[..head].iter().collect::<String>();
    let tail_text = chars[total - tail..].iter().collect::<String>();

    let mut out = String::with_capacity(head + tail + 512);
    out.push_str(&format!(
        "[result too large: {total} characters, saved to {path}]\n"
    ));
    out.push_str(&format!("[first {head} characters]\n"));
    out.push_str(&head_text);
    if !out.ends_with('\n') {
        out.push('\n');
    }
    if omitted > 0 {
        // The note sits on its own line so it cannot be mistaken for the text's own output.
        out.push_str(&format!(
            "\n[... {omitted} characters omitted; read {path} for the rest ...]\n\n"
        ));
    }
    if tail > 0 {
        out.push_str(&format!("[last {tail} characters]\n"));
        out.push_str(&tail_text);
        if !out.ends_with('\n') {
            out.push('\n');
        }
    }
    out.push_str(&format!(
        "[read {path} to see every character; it holds the result as the tool returned it]"
    ));

    Spilled {
        text: out,
        path: path.to_owned(),
        omitted,
        total,
    }
}
