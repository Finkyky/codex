use super::Kind;
use super::Mask;
use super::Options;
use super::find;
use super::redact;
use pretty_assertions::assert_eq;

fn marker() -> Options {
    Options::default()
}

#[test]
fn a_cloud_key_is_found() {
    let text = "key = AKIAIOSFODNN7EXAMPL9";
    let findings = find(text);
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].kind, Kind::CloudKey);
    assert_eq!(
        &text[findings[0].start..findings[0].end],
        "AKIAIOSFODNN7EXAMPL9"
    );
}

#[test]
fn a_github_token_is_found() {
    let text = "export GITHUB_TOKEN=ghp_1234567890abcdefghijklmnopqrstuvwxyz";
    let findings = find(text);
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].kind, Kind::CloudKey);
}

#[test]
fn a_bearer_token_is_found() {
    let text = "Authorization: Bearer eyJhbGciOiJIUzI1NiJ9.payload.sig";
    let findings = find(text);
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].kind, Kind::AuthHeader);
    // The scheme word stays, so the masked text still reads as a header.
    let masked = redact(text, &marker());
    assert!(masked.starts_with("Authorization: Bearer "), "{masked}");
    assert!(masked.contains("[REDACTED]"), "{masked}");
}

#[test]
fn a_private_key_block_is_found_whole() {
    let text =
        "before\n-----BEGIN RSA PRIVATE KEY-----\nMIIEow\n-----END RSA PRIVATE KEY-----\nafter";
    let findings = find(text);
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].kind, Kind::PrivateKey);
    let masked = redact(text, &marker());
    assert!(masked.starts_with("before\n"), "{masked}");
    assert!(masked.ends_with("\nafter"), "{masked}");
    assert!(!masked.contains("MIIEow"), "{masked}");
}

#[test]
fn a_certificate_is_not_a_private_key() {
    let text = "-----BEGIN CERTIFICATE-----\nMIIB\n-----END CERTIFICATE-----";
    assert_eq!(find(text), vec![]);
}

#[test]
fn a_connection_string_password_is_found() {
    let text = "postgres://admin:hunter2pass@db.example.com:5432/app";
    let findings = find(text);
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].kind, Kind::ConnectionString);
    let masked = redact(text, &marker());
    assert!(masked.contains("[REDACTED]@db.example.com"), "{masked}");
    assert!(!masked.contains("hunter2pass"), "{masked}");
}

#[test]
fn a_named_secret_is_found() {
    let text = "api_key = \"a1b2c3d4e5f6g7h8i9j0\"";
    let findings = find(text);
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0].kind, Kind::NamedSecret);
    let masked = redact(text, &marker());
    assert!(!masked.contains("a1b2c3d4e5f6g7h8i9j0"), "{masked}");
}

#[test]
fn a_count_named_like_a_secret_is_left_alone() {
    // The name says token, but the value is a number.
    assert_eq!(find("token_count = 5"), vec![]);
    assert_eq!(find("max_tokens: 4096"), vec![]);
    // A short word is not a credential.
    assert_eq!(find("secret = \"abc\""), vec![]);
}

#[test]
fn a_path_named_like_a_secret_is_left_alone() {
    assert_eq!(find("secret_path = /etc/app/secret.pem"), vec![]);
    assert_eq!(find("token_file = ./tokens.json"), vec![]);
}

#[test]
fn prose_that_mentions_a_secret_is_left_alone() {
    assert_eq!(find("the password is stored in the keychain"), vec![]);
    assert_eq!(find("we rotate the api key every 90 days"), vec![]);
}

#[test]
fn a_short_example_key_is_left_alone() {
    // Too short after the prefix to be a real key.
    assert_eq!(find("AKIA123"), vec![]);
}

#[test]
fn a_prefix_inside_a_word_is_not_a_key() {
    // `sk-` inside `task-` must not match.
    assert_eq!(find("task-1234567890abcdefghij"), vec![]);
}

#[test]
fn several_credentials_are_all_masked() {
    let text = "AKIAIOSFODNN7EXAMPL9 and ghp_1234567890abcdefghijklmnopqrstuvwxyz";
    let masked = redact(text, &marker());
    assert_eq!(masked.matches("[REDACTED]").count(), 2, "{masked}");
}

#[test]
fn stars_keep_the_length_visible() {
    let text = "AKIAIOSFODNN7EXAMPL9";
    let options = Options {
        mask: Mask::Stars,
        skip: &[],
    };
    let masked = redact(text, &options);
    assert_eq!(masked, "*".repeat(text.len()));
}

#[test]
fn a_skipped_kind_is_left_alone() {
    let text = "AKIAIOSFODNN7EXAMPL9";
    let options = Options {
        mask: Mask::Marker,
        skip: &[Kind::CloudKey],
    };
    assert_eq!(redact(text, &options), text);
}

#[test]
fn clean_text_is_returned_unchanged() {
    let text = "nothing to see here\njust a normal line";
    assert_eq!(redact(text, &marker()), text);
    assert_eq!(find(text), vec![]);
}

#[test]
fn findings_do_not_overlap() {
    let text = "Authorization: Bearer AKIAIOSFODNN7EXAMPL9";
    let findings = find(text);
    for pair in findings.windows(2) {
        assert!(pair[0].end <= pair[1].start, "{findings:?}");
    }
}

#[test]
fn multibyte_text_is_not_split() {
    let text = "密钥 = AKIAIOSFODNN7EXAMPL9 结束";
    let masked = redact(text, &marker());
    assert!(masked.starts_with("密钥 = "), "{masked}");
    assert!(masked.ends_with(" 结束"), "{masked}");
    assert!(!masked.contains("AKIA"), "{masked}");
}
