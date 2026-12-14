//! Finds credentials in text so a caller can mask them before the text leaves the machine.
//!
//! A tool result, a log line, or a config dump can carry a token the person never meant to share.
//! Once it reaches a transcript it is in the conversation, in any export, and in whatever the model
//! provider keeps.
//!
//! This crate answers one question: where in this text does a credential sit, and what kind is it?
//! It performs no I/O and holds no policy. A caller decides whether to mask, refuse, or only warn,
//! and what to put in place of a match.
//!
//! Detection is deliberately conservative. A false positive masks a harmless string and the person
//! loses nothing; a false negative leaks a credential. Where a shape is ambiguous, this crate
//! prefers the narrower rule and leaves the text alone rather than masking prose that happens to
//! look like a token.

mod kinds;
mod scan;

pub use kinds::Kind;
pub use scan::Finding;
pub use scan::find;
pub use scan::redact;

/// What to put where a credential was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mask {
    /// Replace the credential with a fixed marker, which keeps the text readable.
    Marker,
    /// Replace every character of the credential with `*`, which keeps its length visible.
    Stars,
}

impl Mask {
    /// The replacement text for a match of `len` bytes.
    pub fn render(self, len: usize) -> String {
        match self {
            Self::Marker => "[REDACTED]".to_owned(),
            Self::Stars => "*".repeat(len),
        }
    }
}

/// How to redact.
#[derive(Debug, Clone, Copy)]
pub struct Options {
    pub mask: Mask,
    /// Kinds to leave alone. A caller that knows a value is a fixture can skip its kind.
    pub skip: &'static [Kind],
}

impl Default for Options {
    fn default() -> Self {
        Self {
            mask: Mask::Marker,
            skip: &[],
        }
    }
}

#[cfg(test)]
mod tests;
