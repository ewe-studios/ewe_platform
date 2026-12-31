//! Verify `Label` and `LabelAlignment` without a platform host.

use foundation_ui::components::language::{Label, LabelAlignment};
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_by_id(child, id))
}

fn has_class(node: &Html, expected: &str) -> bool {
    attr(node, "class").is_some_and(|classes| classes.split_whitespace().any(|c| c == expected))
}

fn collect_text(node: &Html, out: &mut String) {
    if let Some(text) = &node.text {
        out.push_str(text.as_ref());
    }
    for child in &node.children {
        collect_text(child, out);
    }
}

fn text_of(node: &Html) -> String {
    let mut out = String::new();
    collect_text(node, &mut out);
    out
}

#[test]
fn default_label_renders_named_text_without_alignment_class() {
    assert_eq!(LabelAlignment::default(), LabelAlignment::Start);

    let rendered = Label::new("account-label", "Account details").render();
    assert_eq!(attr(&rendered, "id"), Some("account-label"));
    assert_eq!(attr(&rendered, "class"), None);
    assert_eq!(text_of(&rendered), "Account details");
}

#[test]
fn alignment_and_utility_classes_merge_in_order() {
    let centered = Label::new("center-label", "Center aligned")
        .with_alignment(LabelAlignment::Center)
        .with_utility_classes("kit-label-text kit-label-full")
        .render();
    assert_eq!(attr(&centered, "id"), Some("center-label"));
    assert!(has_class(&centered, "label-align-center"));
    assert!(has_class(&centered, "kit-label-text"));
    assert!(has_class(&centered, "kit-label-full"));

    let end_aligned = Label::new("end-label", "End aligned")
        .with_alignment(LabelAlignment::End)
        .render();
    assert!(has_class(&end_aligned, "label-align-end"));
    assert!(!has_class(&end_aligned, "label-align-center"));
}

#[test]
fn render_masked_replaces_every_unicode_character_with_bullet() {
    let latin = Label::new("latin-masked", "$9,182.10")
        .with_utility_classes("kit-label-balance")
        .render_masked();
    assert_eq!(attr(&latin, "id"), Some("latin-masked"));
    assert!(has_class(&latin, "kit-label-balance"));
    assert_eq!(text_of(&latin), "•••••••••");

    let cjk = Label::new("cjk-masked", "AAA中文BB").render_masked();
    assert_eq!(text_of(&cjk), "•••••••");

    let empty = Label::new("empty-masked", "").render_masked();
    assert_eq!(text_of(&empty), "");
}

#[test]
fn match_ranges_handles_substring_prefix_case_and_cjk() {
    assert_eq!(
        Label::match_ranges("Design system documentation", "", false),
        Vec::<core::ops::Range<usize>>::new()
    );

    let sub = Label::match_ranges("Design system documentation", "SYSTEM", false);
    assert_eq!(sub, vec![7..13]);

    let cjk = Label::match_ranges("AAA中文BB", "中文", false);
    assert_eq!(cjk, vec![3..9]);
    assert_eq!(&"AAA中文BB"[cjk[0].clone()], "中文");

    let repeated = Label::match_ranges("ababa", "ab", false);
    assert_eq!(repeated, vec![0..2, 2..4]);

    let prefix_miss = Label::match_ranges("Design system documentation", "system", true);
    assert_eq!(prefix_miss, Vec::<core::ops::Range<usize>>::new());

    let prefix_hit = Label::match_ranges("Design system documentation", "design", true);
    assert_eq!(prefix_hit, vec![0..6]);
}

#[test]
fn render_highlighted_splits_matched_spans_and_sets_accessible_label() {
    let label = Label::new("search-result", "Design system documentation")
        .with_utility_classes("kit-label-text")
        .with_match_classes("kit-label-match");

    let plain = label.render_highlighted("Design system documentation", "");
    assert_eq!(attr(&plain, "id"), Some("search-result"));
    assert!(!has_class(&plain, "label-highlighted"));
    assert_eq!(text_of(&plain), "Design system documentation");

    let highlighted = label.render_highlighted("Design system documentation", "system");
    assert_eq!(attr(&highlighted, "id"), Some("search-result"));
    assert!(has_class(&highlighted, "label-highlighted"));
    assert!(has_class(&highlighted, "kit-label-text"));
    assert_eq!(
        attr(&highlighted, "a11y_label"),
        Some("Design system documentation")
    );
    assert_eq!(attr(&highlighted, "axis"), Some("horizontal"));
    assert_eq!(highlighted.children.len(), 3);
    assert_eq!(text_of(&highlighted.children[0]), "Design ");
    assert!(!has_class(&highlighted.children[0], "label-match"));
    assert_eq!(text_of(&highlighted.children[1]), "system");
    assert!(has_class(&highlighted.children[1], "label-match"));
    assert!(has_class(&highlighted.children[1], "kit-label-match"));
    assert_eq!(text_of(&highlighted.children[2]), " documentation");

    let prefix_only =
        label.render_highlighted_with_options("Design system documentation", "system", true);
    assert!(!has_class(&prefix_only, "label-highlighted"));
    assert_eq!(text_of(&prefix_only), "Design system documentation");
}

#[test]
fn render_with_secondary_pairs_primary_and_secondary_nodes() {
    let paired = Label::new("owner-primary", "Workspace owner")
        .with_utility_classes("kit-label-semibold")
        .with_secondary_name("owner-secondary")
        .with_secondary_classes("kit-label-secondary")
        .render_with_secondary("Administrator");

    assert_eq!(attr(&paired, "axis"), Some("horizontal"));
    assert_eq!(attr(&paired, "align"), Some("center"));
    assert_eq!(attr(&paired, "spacing"), Some("4"));

    let primary = find_by_id(&paired, "owner-primary").expect("Primary label node");
    assert_eq!(text_of(primary), "Workspace owner");
    assert!(has_class(primary, "kit-label-semibold"));

    let secondary = find_by_id(&paired, "owner-secondary").expect("Secondary label node");
    assert_eq!(text_of(secondary), "Administrator");
    assert!(has_class(secondary, "label-secondary"));
    assert!(has_class(secondary, "kit-label-secondary"));
}
