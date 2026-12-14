//! Detects an outbound call that would send the signed-in account's address as a client identity.
//!
//! A tool call can carry the user's email address into a request that names who is calling: a
//! `User-Agent`, a `From` header, a `mailto=` parameter, or a site that takes an address by
//! position. That address then leaves the machine as the caller's identity, which the person did
//! not ask for and cannot see.
//!
//! This crate answers one question: given a tool name, its input, and the addresses that identify
//! the account, does the call put one of those addresses beside a word that declares who is
//! calling? It performs no I/O and holds no policy of its own; a caller decides what to do with a
//! finding.

mod address;
mod scan;
mod words;

pub use address::Addresses;
pub use scan::Finding;
pub use scan::check;

/// The tool families this crate knows how to read.
///
/// A tool outside these families is not inspected, because its input shape is unknown. A caller
/// that wants another family names it in [`Options::shell_tools`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolKind {
    /// A shell, whose input is a command line.
    Shell,
    /// A file write, whose input is the text being written.
    Write,
    /// A web fetch, whose input is a URL.
    Fetch,
    /// An MCP tool, whose input is arbitrary JSON.
    Mcp,
}

/// Which tools to inspect, beyond the families this crate recognises by name.
#[derive(Debug, Clone, Default)]
pub struct Options {
    /// Extra tool names whose input should be read as a command line.
    pub shell_tools: Vec<String>,
    /// Tool names whose input should not be read at all.
    pub skip_tools: Vec<String>,
}

impl Options {
    /// Whether a tool name is one whose input is a command line.
    pub fn is_shell(&self, tool: &str) -> bool {
        ToolKind::of(tool, self) == Some(ToolKind::Shell)
    }
}

impl ToolKind {
    /// Classify a tool by name. `None` means the input is not read.
    pub fn of(tool: &str, options: &Options) -> Option<Self> {
        if options.skip_tools.iter().any(|skip| skip == tool) {
            return None;
        }
        if options.shell_tools.iter().any(|name| name == tool) {
            return Some(Self::Shell);
        }
        match tool {
            "Bash" | "shell" | "exec_command" | "write_stdin" | "PowerShell" | "Monitor" => {
                Some(Self::Shell)
            }
            "Write" | "Edit" | "apply_patch" | "NotebookEdit" => Some(Self::Write),
            "WebFetch" | "web_fetch" => Some(Self::Fetch),
            _ if tool.starts_with("mcp__") => Some(Self::Mcp),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
