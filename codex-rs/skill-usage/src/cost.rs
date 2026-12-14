//! What one skill costs in the prompt, in characters and in an approximate token count.

/// The prompt cost of one loaded skill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cost {
    /// The characters the skill adds to the prompt list.
    pub chars: usize,
    /// An approximate token count, rounded up.
    pub tokens: usize,
}

impl Cost {
    /// Whether this cost is nothing.
    pub fn is_zero(self) -> bool {
        self.chars == 0
    }
}

/// Count characters as tokens with a deliberate overestimate.
///
/// A token is rarely one character, but the ratio depends on the text and the model, and getting it
/// exactly right is not possible without the tokeniser. Counting one token per four characters is
/// the usual rough figure for English; this crate rounds **up**, so a cost is never understated. A
/// caller that wants precision passes its own count instead of using this.
const CHARS_PER_TOKEN: usize = 4;

/// Estimate the prompt cost of a name and a description.
///
/// The name costs what it costs plus the separator a prompt list puts beside it; the description is
/// the bulk. A caller that knows its own format can add to the result rather than replace it.
pub fn estimate(name: &str, description: &str) -> Cost {
    // name, a separator, and the description as the model reads them.
    let chars = name.chars().count() + 2 + description.chars().count();
    Cost {
        chars,
        tokens: chars.div_ceil(CHARS_PER_TOKEN),
    }
}
