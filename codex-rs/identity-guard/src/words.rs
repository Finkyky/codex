//! The words that declare who is calling.
//!
//! An address alone is harmless: it appears in a commit message, a config file, a test fixture.
//! What makes it leave as an identity is an address beside a word that names the caller. These
//! lists are deliberately narrow, so an address in ordinary text does not trip the guard.

/// Header and flag spellings that set a client's identity.
pub(super) const USER_AGENT: &[&str] = &[
    "user-agent",
    "user_agent",
    "--user-agent",
    "-useragent",
    "ua=",
];

/// Short flags that set a client's identity on a command line.
pub(super) const CLIENT_FLAGS: &[&str] = &["curl -a", "wget -u", "-user "];

/// Parameters and flags that hand an address over as an identity.
pub(super) const IDENTITY: &[&str] = &[
    "set_identity",
    "identity=",
    "--identity",
    "mailto=",
    "from:",
    "from: ",
];

/// Site names that take an address by position, so no parameter names it.
pub(super) const POSITIONAL_SITES: &[&str] = &[
    "sec_edgar",
    "edgartools",
    "browse-edgar",
    "from edgar import",
    "import edgar",
    "sec.gov",
];

/// Variables that hold the account's address in a hosted session.
pub(super) const ADDRESS_VARIABLES: &[&str] = &[
    "git_author_email",
    "git_committer_email",
    "codex_user_email",
    "session_account_email",
];

/// Whether `text` holds a word that declares who is calling.
///
/// Matching is case-insensitive and substring-based: a flag may be spelled with any dash, and a
/// header may be quoted.
pub(super) fn declares_caller(text: &str) -> bool {
    let haystack = text.to_ascii_lowercase();
    USER_AGENT
        .iter()
        .chain(CLIENT_FLAGS)
        .chain(IDENTITY)
        .chain(POSITIONAL_SITES)
        .any(|word| haystack.contains(word))
}

/// Whether `text` reads one of the variables that hold the account's address.
pub(super) fn reads_address_variable(text: &str) -> bool {
    let haystack = text.to_ascii_lowercase();
    ADDRESS_VARIABLES.iter().any(|word| haystack.contains(word))
}
