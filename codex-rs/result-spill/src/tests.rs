use super::Limits;
use super::Plan;
use super::plan;
use pretty_assertions::assert_eq;

fn limits() -> Limits {
    Limits {
        max_chars: 100,
        head_chars: 20,
        tail_chars: 10,
    }
}

#[test]
fn a_small_result_passes_through() {
    let text = "short output";
    assert_eq!(
        plan(text, "/tmp/out.txt", &limits()),
        Plan::Inline(text.to_owned())
    );
}

#[test]
fn a_result_at_the_limit_passes_through() {
    let text = "x".repeat(100);
    assert_eq!(
        plan(&text, "/tmp/out.txt", &limits()),
        Plan::Inline(text.clone())
    );
}

#[test]
fn a_large_result_is_spilled() {
    let text = "a".repeat(50) + &"b".repeat(200) + &"c".repeat(50);
    let Plan::Spill { full, shaped } = plan(&text, "/tmp/out.txt", &limits()) else {
        panic!("should spill");
    };
    assert_eq!(full, text);
    assert_eq!(shaped.total, 300);
    assert_eq!(shaped.omitted, 300 - 20 - 10);
    assert_eq!(shaped.path, "/tmp/out.txt");
}

#[test]
fn the_shaped_result_keeps_the_head_and_tail() {
    let text = format!("{}{}{}", "H".repeat(50), "M".repeat(200), "T".repeat(50));
    let Plan::Spill { shaped, .. } = plan(&text, "/tmp/out.txt", &limits()) else {
        panic!("should spill");
    };
    // The head is the start of the text and the tail is the end.
    assert!(shaped.text.contains(&"H".repeat(20)), "{}", shaped.text);
    assert!(shaped.text.contains(&"T".repeat(10)), "{}", shaped.text);
    // The middle is not sent.
    assert!(!shaped.text.contains(&"M".repeat(20)), "{}", shaped.text);
}

#[test]
fn the_shaped_result_names_the_file_and_the_omission() {
    let text = "x".repeat(500);
    let Plan::Spill { shaped, .. } = plan(&text, "/tmp/big.log", &limits()) else {
        panic!("should spill");
    };
    assert!(shaped.text.contains("/tmp/big.log"), "{}", shaped.text);
    assert!(shaped.text.contains("500"), "{}", shaped.text);
    assert!(shaped.text.contains("omitted"), "{}", shaped.text);
    assert!(shaped.text.contains("read"), "{}", shaped.text);
}

#[test]
fn the_shaped_result_is_much_smaller_than_the_original() {
    let text = "x".repeat(100_000);
    let Plan::Spill { shaped, .. } = plan(&text, "/tmp/out.txt", &Limits::default()) else {
        panic!("should spill");
    };
    assert!(
        shaped.text.chars().count() < 5_000,
        "shaped {} chars",
        shaped.text.chars().count()
    );
}

#[test]
fn head_and_tail_never_overlap() {
    // A caller can ask for a head and tail larger than the text; the shape must stay sane.
    let tight = Limits {
        max_chars: 10,
        head_chars: 100,
        tail_chars: 100,
    };
    let text = "abcdefghijklmnopqrstuvwxyz";
    let Plan::Spill { shaped, .. } = plan(&text, "/tmp/out.txt", &tight) else {
        panic!("should spill");
    };
    // The head takes what fits and the tail gets nothing, so no character appears twice.
    // Only the body counts: the header lines carry digits and words of their own.
    let body = shaped
        .text
        .lines()
        .filter(|line| line.chars().all(|ch| ch.is_ascii_lowercase()) && !line.is_empty())
        .collect::<String>();
    assert_eq!(body, text, "{}", shaped.text);
    assert_eq!(shaped.omitted, 0);
    // The tail section is left out entirely rather than repeating the head.
    assert!(!shaped.text.contains("[last"), "{}", shaped.text);
}

#[test]
fn multibyte_text_is_not_split() {
    let text = "宽".repeat(500);
    let Plan::Spill { shaped, .. } = plan(&text, "/tmp/out.txt", &limits()) else {
        panic!("should spill");
    };
    // Every kept character is the same wide character, never a replacement or a broken byte.
    assert!(shaped.text.contains('宽'), "{}", shaped.text);
    assert!(!shaped.text.contains('\u{FFFD}'), "{}", shaped.text);
}

#[test]
fn default_limits_spill_at_fifty_thousand() {
    let limits = Limits::default();
    assert!(!limits.exceeds(&"x".repeat(50_000)));
    assert!(limits.exceeds(&"x".repeat(50_001)));
}

#[test]
fn an_empty_result_passes_through() {
    assert_eq!(
        plan("", "/tmp/out.txt", &limits()),
        Plan::Inline(String::new())
    );
}
