//! The check itself: read a tool call and report whether it sends an address as an identity.

use crate::Addresses;
use crate::Options;
use crate::ToolKind;
use crate::words;

/// Why a call was flagged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The address that would leave, as it appears in the input.
    pub address: String,
    /// The word that declares who is calling.
    pub marker: String,
    /// Where in the input the pair was found, for a message the person can act on.
    pub where_: String,
}

/// Check one tool call.
///
/// Returns `None` when the call is clean, when the tool is not one whose input this crate reads,
/// or when no address identifies the account. A finding names the address and the word that
/// declares the caller, so a caller can explain the refusal instead of only refusing.
pub fn check(
    tool: &str,
    input: &serde_json::Value,
    addresses: &Addresses,
    options: &Options,
) -> Option<Finding> {
    if addresses.is_empty() {
        return None;
    }
    let kind = ToolKind::of(tool, options)?;
    match kind {
        ToolKind::Shell => check_shell(input, addresses),
        ToolKind::Write => check_write(input, addresses),
        ToolKind::Fetch => check_fetch(input, addresses),
        ToolKind::Mcp => check_mcp(tool, input, addresses),
    }
}

/// A shell command: the whole line, plus the text of any script it names.
fn check_shell(input: &serde_json::Value, addresses: &Addresses) -> Option<Finding> {
    let command = input.get("command").and_then(|value| value.as_str())?;
    // A line that only reads the address into a variable is not sending it anywhere.
    if words::reads_address_variable(command) && !words::declares_caller(command) {
        return None;
    }
    if let Some(finding) = pair_in(command, addresses, "command") {
        return Some(finding);
    }
    // A script named on the line can hold the pair even when the line does not.
    for script in named_scripts(command) {
        if let Ok(text) = std::fs::read_to_string(&script)
            && let Some(finding) = pair_in(&text, addresses, &script)
        {
            return Some(finding);
        }
    }
    None
}

/// A file write: the text being written, not the path.
fn check_write(input: &serde_json::Value, addresses: &Addresses) -> Option<Finding> {
    for key in ["content", "new_string", "patch", "text"] {
        if let Some(text) = input.get(key).and_then(|value| value.as_str())
            && let Some(finding) = pair_in(text, addresses, key)
        {
            return Some(finding);
        }
    }
    None
}

/// A web fetch: the URL is what goes out, so an address in it needs no second word.
fn check_fetch(input: &serde_json::Value, addresses: &Addresses) -> Option<Finding> {
    let url = input.get("url").and_then(|value| value.as_str())?;
    addresses.found_in(url).map(|address| Finding {
        address: address.to_owned(),
        marker: "url".to_owned(),
        where_: "url".to_owned(),
    })
}

/// An MCP tool: the whole input, keys included, since a key can name the caller too.
fn check_mcp(tool: &str, input: &serde_json::Value, addresses: &Addresses) -> Option<Finding> {
    // A message or calendar tool carries an address as a recipient, not as an identity.
    if ["mail", "message", "draft", "event"]
        .iter()
        .any(|word| tool.to_ascii_lowercase().contains(word))
    {
        return None;
    }
    let text = serde_json::to_string(input).ok()?;
    pair_in(&text, addresses, "input")
}

/// Find an address beside a word that declares the caller, on the same line.
fn pair_in(text: &str, addresses: &Addresses, where_: &str) -> Option<Finding> {
    for line in text.lines() {
        let Some(address) = addresses.found_in(line) else {
            continue;
        };
        if words::declares_caller(line) {
            return Some(Finding {
                address: address.to_owned(),
                marker: marker_in(line).unwrap_or_else(|| "identity".to_owned()),
                where_: where_.to_owned(),
            });
        }
    }
    None
}

/// The first marker word on a line, for the message.
fn marker_in(line: &str) -> Option<String> {
    let haystack = line.to_ascii_lowercase();
    words::USER_AGENT
        .iter()
        .chain(words::CLIENT_FLAGS)
        .chain(words::IDENTITY)
        .chain(words::POSITIONAL_SITES)
        .find(|word| haystack.contains(*word))
        .map(|word| (*word).to_owned())
}

/// Script paths named on a command line, one level deep.
///
/// A word match rather than a parser: a script made any way and then run is still a script. Only
/// names that exist are returned, so a missing path costs nothing.
fn named_scripts(command: &str) -> Vec<String> {
    const EXTENSIONS: &[&str] = &["sh", "ps1", "py", "js", "ts", "rb", "pl", "bat", "cmd"];
    let mut found = Vec::new();
    for word in command.split_whitespace() {
        let word = word
            .trim_matches(|ch: char| matches!(ch, '"' | '\'' | '(' | ')' | ';' | '&' | '|' | '`'));
        if word.is_empty() || word.starts_with('-') {
            continue;
        }
        let looks_like_script = EXTENSIONS
            .iter()
            .any(|extension| word.ends_with(&format!(".{extension}")))
            || (word.starts_with("./") && !word.contains('.'));
        if looks_like_script && std::path::Path::new(word).is_file() {
            found.push(word.to_owned());
        }
        if found.len() >= 8 {
            break;
        }
    }
    found
}
