use super::Loaded;
use super::estimate;
use super::report;
use super::unused;
use pretty_assertions::assert_eq;

#[test]
fn a_cost_counts_the_name_and_the_description() {
    let cost = estimate("review", "Check a diff for problems.");
    // "review" + separator + the description's 26 characters.
    assert_eq!(cost.chars, 6 + 2 + 26);
    // Rounded up, so a cost is never understated.
    assert_eq!(cost.tokens, (6 + 2 + 26usize).div_ceil(4));
}

#[test]
fn an_empty_skill_costs_only_its_name() {
    let cost = estimate("x", "");
    assert_eq!(cost.chars, 3);
    assert!(!cost.is_zero());
}

#[test]
fn a_longer_description_costs_more() {
    let short = estimate("a", "short");
    let long = estimate("a", &"x".repeat(400));
    assert!(long.chars > short.chars);
    assert!(long.tokens > short.tokens);
}

#[test]
fn a_report_lists_the_largest_cost_first() {
    let loaded = vec![
        Loaded::new("small", "tiny"),
        Loaded::new("huge", &"x".repeat(800)),
        Loaded::new("medium", &"x".repeat(200)),
    ];
    let built = report(&loaded);
    assert_eq!(built.items[0].name, "huge");
    assert_eq!(built.items[1].name, "medium");
    assert_eq!(built.items[2].name, "small");
}

#[test]
fn equal_costs_sort_by_name() {
    let loaded = vec![Loaded::new("zebra", "same"), Loaded::new("alpha", "same")];
    let built = report(&loaded);
    assert_eq!(built.items[0].name, "alpha");
    assert_eq!(built.items[1].name, "zebra");
}

#[test]
fn the_total_adds_every_skill() {
    let loaded = vec![Loaded::new("a", "one"), Loaded::new("b", "two")];
    let built = report(&loaded);
    let expected: usize = built.items.iter().map(|item| item.cost.chars).sum();
    assert_eq!(built.total_chars, expected);
    assert!(built.total_tokens > 0);
}

#[test]
fn an_unused_skill_is_flagged() {
    let loaded = vec![
        Loaded::new("used", "d").invoked(3),
        Loaded::new("idle", "d"),
    ];
    let built = report(&loaded);
    let idle = built
        .items
        .iter()
        .find(|item| item.name == "idle")
        .expect("item");
    assert!(idle.is_unused());
    let used = built
        .items
        .iter()
        .find(|item| item.name == "used")
        .expect("item");
    assert!(!used.is_unused());
}

#[test]
fn unused_returns_only_the_idle_skills() {
    let loaded = vec![
        Loaded::new("used", "d").invoked(1),
        Loaded::new("idle_big", &"x".repeat(500)),
        Loaded::new("idle_small", "d"),
    ];
    let idle = unused(&loaded);
    assert_eq!(idle.len(), 2);
    // The expensive idle skill comes first, because that is the one worth acting on.
    assert_eq!(idle[0].name, "idle_big");
    assert_eq!(idle[1].name, "idle_small");
}

#[test]
fn chars_per_use_is_none_for_an_unused_skill() {
    let loaded = vec![
        Loaded::new("used", &"x".repeat(100)).invoked(2),
        Loaded::new("idle", &"x".repeat(100)),
    ];
    let built = report(&loaded);
    let used = built
        .items
        .iter()
        .find(|item| item.name == "used")
        .expect("item");
    let idle = built
        .items
        .iter()
        .find(|item| item.name == "idle")
        .expect("item");
    // Dividing by zero would be infinite; None says the question does not apply.
    assert!(idle.chars_per_use().is_none());
    let expected = used.cost.chars as f64 / 2.0;
    assert_eq!(used.chars_per_use(), Some(expected));
}

#[test]
fn a_skill_invoked_many_times_earns_its_cost() {
    let loaded = vec![
        Loaded::new("heavy", &"x".repeat(400)).invoked(1),
        Loaded::new("light", &"x".repeat(40)).invoked(20),
    ];
    let built = report(&loaded);
    let heavy = built
        .items
        .iter()
        .find(|item| item.name == "heavy")
        .expect("item");
    let light = built
        .items
        .iter()
        .find(|item| item.name == "light")
        .expect("item");
    // The cheap skill used often costs less per use than the expensive one used once.
    assert!(
        light.chars_per_use().unwrap() < heavy.chars_per_use().unwrap(),
        "light {:?} vs heavy {:?}",
        light.chars_per_use(),
        heavy.chars_per_use()
    );
}

#[test]
fn an_empty_list_reports_nothing() {
    let built = report(&[]);
    assert!(built.items.is_empty());
    assert_eq!(built.total_chars, 0);
    assert_eq!(built.total_tokens, 0);
    assert!(unused(&[]).is_empty());
}

#[test]
fn multibyte_text_is_counted_by_character_not_byte() {
    // Ten CJK characters is ten characters, not thirty bytes.
    let cost = estimate("宽", &"宽".repeat(10));
    assert_eq!(cost.chars, 1 + 2 + 10);
}
