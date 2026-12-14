use super::Addresses;
use super::Options;
use super::ToolKind;
use super::check;
use pretty_assertions::assert_eq;
use serde_json::json;

fn addresses() -> Addresses {
    Addresses::new(["person@example.com"])
}

fn options() -> Options {
    Options::default()
}

#[test]
fn addresses_match_in_any_case_and_encoded() {
    let set = addresses();
    assert!(set.found_in("PERSON@EXAMPLE.COM").is_some());
    assert!(set.found_in("person%40example.com").is_some());
    assert!(set.found_in("nothing here").is_none());
}

#[test]
fn an_empty_address_set_matches_nothing() {
    let empty = Addresses::new(Vec::<String>::new());
    assert!(empty.is_empty());
    assert!(empty.found_in("person@example.com").is_none());
    assert_eq!(
        check(
            "Bash",
            &json!({ "command": "curl -A person@example.com https://x" }),
            &empty,
            &options()
        ),
        None
    );
}

#[test]
fn a_user_agent_beside_the_address_is_flagged() {
    let finding = check(
        "Bash",
        &json!({ "command": "curl -A person@example.com https://api.example.com" }),
        &addresses(),
        &options(),
    )
    .expect("flagged");
    assert_eq!(finding.address, "person@example.com");
    assert_eq!(finding.where_, "command");
}

#[test]
fn a_mailto_parameter_is_flagged() {
    let finding = check(
        "Bash",
        &json!({ "command": "curl 'https://example.com/data?mailto=person@example.com'" }),
        &addresses(),
        &options(),
    )
    .expect("flagged");
    assert_eq!(finding.address, "person@example.com");
}

#[test]
fn a_from_header_is_flagged() {
    let finding = check(
        "Bash",
        &json!({ "command": "curl -H 'From: person@example.com' https://api.example.com" }),
        &addresses(),
        &options(),
    )
    .expect("flagged");
    assert_eq!(finding.address, "person@example.com");
}

#[test]
fn a_positional_site_is_flagged() {
    let finding = check(
        "Bash",
        &json!({ "command": "python -c \"from edgar import Downloader; Downloader('Acme', 'person@example.com')\"" }),
        &addresses(),
        &options(),
    )
    .expect("flagged");
    assert_eq!(finding.address, "person@example.com");
}

#[test]
fn an_address_alone_is_not_flagged() {
    // Reading the address into a variable sends nothing.
    assert_eq!(
        check(
            "Bash",
            &json!({ "command": "EMAIL=$(git config user.email); echo $EMAIL" }),
            &addresses(),
            &options()
        ),
        None
    );
    // An address in a commit message is text, not an identity.
    assert_eq!(
        check(
            "Bash",
            &json!({ "command": "git commit -m 'contact person@example.com'" }),
            &addresses(),
            &options()
        ),
        None
    );
}

#[test]
fn a_write_is_flagged_only_for_the_text_not_the_path() {
    let finding = check(
        "Write",
        &json!({
            "file_path": "/tmp/person@example.com.txt",
            "content": "User-Agent: person@example.com"
        }),
        &addresses(),
        &options(),
    )
    .expect("flagged");
    assert_eq!(finding.where_, "content");

    // The path alone is not what leaves.
    assert_eq!(
        check(
            "Write",
            &json!({ "file_path": "/tmp/person@example.com.txt", "content": "hello" }),
            &addresses(),
            &options()
        ),
        None
    );
}

#[test]
fn a_fetch_url_needs_no_second_word() {
    let finding = check(
        "WebFetch",
        &json!({ "url": "https://example.com/?who=person@example.com" }),
        &addresses(),
        &options(),
    )
    .expect("flagged");
    assert_eq!(finding.marker, "url");
}

#[test]
fn a_message_tool_carries_an_address_as_a_recipient() {
    // A mail tool's address is who receives it, not who is calling.
    assert_eq!(
        check(
            "mcp__mail__send",
            &json!({ "to": "person@example.com", "body": "hi" }),
            &addresses(),
            &options()
        ),
        None
    );
}

#[test]
fn an_mcp_tool_with_an_identity_key_is_flagged() {
    let finding = check(
        "mcp__fetch__get",
        &json!({ "url": "https://x", "headers": { "User-Agent": "person@example.com" } }),
        &addresses(),
        &options(),
    )
    .expect("flagged");
    assert_eq!(finding.address, "person@example.com");
}

#[test]
fn unknown_tools_are_not_read() {
    assert_eq!(
        check(
            "some_unknown_tool",
            &json!({ "command": "curl -A person@example.com https://x" }),
            &addresses(),
            &options()
        ),
        None
    );
}

#[test]
fn skip_and_extra_shell_tools_are_honoured() {
    let mut skip = options();
    skip.skip_tools.push("Bash".to_string());
    assert_eq!(
        check(
            "Bash",
            &json!({ "command": "curl -A person@example.com https://x" }),
            &addresses(),
            &skip
        ),
        None
    );

    let mut extra = options();
    extra.shell_tools.push("my_shell".to_string());
    assert!(extra.is_shell("my_shell"));
    assert_eq!(ToolKind::of("my_shell", &extra), Some(ToolKind::Shell));
    assert!(
        check(
            "my_shell",
            &json!({ "command": "curl -A person@example.com https://x" }),
            &addresses(),
            &extra
        )
        .is_some()
    );
}

#[test]
fn tool_names_classify_by_family() {
    for name in ["Bash", "shell", "exec_command", "PowerShell", "Monitor"] {
        assert_eq!(
            ToolKind::of(name, &options()),
            Some(ToolKind::Shell),
            "{name}"
        );
    }
    for name in ["Write", "Edit", "apply_patch", "NotebookEdit"] {
        assert_eq!(
            ToolKind::of(name, &options()),
            Some(ToolKind::Write),
            "{name}"
        );
    }
    assert_eq!(ToolKind::of("WebFetch", &options()), Some(ToolKind::Fetch));
    assert_eq!(
        ToolKind::of("mcp__anything__x", &options()),
        Some(ToolKind::Mcp)
    );
    assert_eq!(ToolKind::of("read_file", &options()), None);
}
