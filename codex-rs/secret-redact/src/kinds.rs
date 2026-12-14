//! The credential shapes this crate recognises.

/// A kind of credential, so a caller can report what it found without printing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A cloud provider access key with a recognisable prefix.
    CloudKey,
    /// A bearer or basic token in an authorization header.
    AuthHeader,
    /// A key-value pair whose name says it holds a secret.
    NamedSecret,
    /// A private key block.
    PrivateKey,
    /// A connection string with an embedded password.
    ConnectionString,
    /// A long random-looking string assigned to a variable.
    OpaqueToken,
}

impl Kind {
    /// A short name for a message, so a person knows what was masked.
    pub fn label(self) -> &'static str {
        match self {
            Self::CloudKey => "cloud access key",
            Self::AuthHeader => "authorization header",
            Self::NamedSecret => "named secret",
            Self::PrivateKey => "private key",
            Self::ConnectionString => "connection string",
            Self::OpaqueToken => "token",
        }
    }
}

/// Prefixes that only appear on a real cloud key, so a match needs no second signal.
///
/// Each entry is a prefix and the shortest run of key characters that must follow it. The length
/// floor is what keeps a documentation example like `AKIAIOSFODNN7EXAMPLE` out of the results only
/// when it is genuinely short; a full-length example is still masked, which is the safe side.
pub(super) const CLOUD_PREFIXES: &[(&str, usize)] = &[
    ("AKIA", 16), // AWS access key id
    ("ASIA", 16), // AWS temporary access key
    ("AGPA", 16), // AWS group
    ("AIDA", 16), // AWS user
    ("AROA", 16), // AWS role
    ("ghp_", 36), // GitHub personal access token
    ("gho_", 36), // GitHub OAuth
    ("ghu_", 36), // GitHub user-to-server
    ("ghs_", 36), // GitHub server-to-server
    ("ghr_", 36), // GitHub refresh
    ("github_pat_", 22),
    ("glpat-", 20), // GitLab personal access token
    ("xoxb-", 10),  // Slack bot
    ("xoxp-", 10),  // Slack user
    ("xoxa-", 10),  // Slack app
    ("sk-", 20),    // generic secret key
    ("sk_live_", 20),
    ("sk_test_", 20),
    ("rk_live_", 20),
    ("AIza", 35),  // Google API key
    ("ya29.", 20), // Google OAuth access token
    ("npm_", 36),  // npm token
    ("pypi-", 20), // PyPI token
    ("SG.", 20),   // SendGrid
    ("SK", 30),    // Twilio, matched only with a second signal
];

/// Names whose value is a secret, for the `name = value` shape.
///
/// Matching is on the name alone, so a caller that writes `token_count = 5` is not masked: the
/// value must also look like a credential, which [`super::scan`] checks.
pub(super) const SECRET_NAMES: &[&str] = &[
    "password",
    "passwd",
    "secret",
    "token",
    "api_key",
    "apikey",
    "api-key",
    "access_key",
    "access-key",
    "secret_key",
    "secret-key",
    "private_key",
    "private-key",
    "auth_token",
    "auth-token",
    "client_secret",
    "client-secret",
    "credentials",
    "passphrase",
];

/// Header names that carry a credential.
pub(super) const AUTH_HEADERS: &[&str] = &["authorization", "proxy-authorization", "x-api-key"];
