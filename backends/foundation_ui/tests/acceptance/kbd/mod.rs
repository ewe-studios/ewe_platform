//! Verify `Kbd` and `KbdStyle` rendering without a platform host.

use foundation_ui::components::{Kbd, KbdStyle};
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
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
fn default_style_is_plain_passive_text() {
    assert_eq!(KbdStyle::default(), KbdStyle::Plain);

    let rendered = Kbd::new("kbd-save", "⌘S").render();
    assert_eq!(rendered.tag.as_ref().and_then(|t| t.name()), Some("Text"));
    assert_eq!(attr(&rendered, "id"), Some("kbd-save"));
    assert_eq!(attr(&rendered, "class"), Some("kbd kbd-plain"));
    assert!(has_class(&rendered, "kbd"));
    assert!(has_class(&rendered, "kbd-plain"));
    assert!(!has_class(&rendered, "kbd-outlined"));
    assert_eq!(text_of(&rendered), "⌘S");
    assert_eq!(attr(&rendered, "on_click"), None);
    assert_eq!(attr(&rendered, "on_press"), None);
    assert_eq!(attr(&rendered, "href"), None);
}

#[test]
fn style_builders_select_plain_and_outlined_classes() {
    let outlined = Kbd::new("kbd-outlined-shift-p", "⇧⌘P").outlined().render();
    assert_eq!(attr(&outlined, "id"), Some("kbd-outlined-shift-p"));
    assert_eq!(attr(&outlined, "class"), Some("kbd kbd-outlined"));
    assert_eq!(text_of(&outlined), "⇧⌘P");

    let reset_plain = Kbd::new("kbd-reset", "⏎")
        .with_style(KbdStyle::Outlined)
        .plain()
        .render();
    assert_eq!(attr(&reset_plain, "class"), Some("kbd kbd-plain"));

    let via_enum = Kbd::new("kbd-enum", "⌃⌘T")
        .with_style(KbdStyle::Outlined)
        .render();
    assert_eq!(attr(&via_enum, "class"), Some("kbd kbd-outlined"));
}

#[test]
fn utility_classes_append_after_style_and_ignore_empty_values() {
    let with_extra = Kbd::new("kbd-plus", "⌘+")
        .plain()
        .with_utility_classes("explorer-keycap keycap-plain kbd-plus-width")
        .render();
    assert_eq!(
        attr(&with_extra, "class"),
        Some("kbd kbd-plain explorer-keycap keycap-plain kbd-plus-width")
    );

    let with_empty = Kbd::new("kbd-empty-extra", "Esc")
        .outlined()
        .with_utility_classes("")
        .render();
    assert_eq!(attr(&with_empty, "class"), Some("kbd kbd-outlined"));
}

#[test]
fn literal_labels_and_punctuation_render_verbatim() {
    let cases = [
        ("kbd-minus", "⌘-"),
        ("kbd-plus", "⌘+"),
        ("kbd-escape", "⎋"),
        ("kbd-slash", "/"),
        ("kbd-label-esc", "Esc"),
        ("kbd-label-range", "⌘1–9"),
        ("kbd-label-arrows", "↑↓"),
        ("kbd-label-choice", "Enter / Tab"),
    ];
    for (id, label) in cases {
        let rendered = Kbd::new(id, label).render();
        assert_eq!(attr(&rendered, "id"), Some(id));
        assert_eq!(text_of(&rendered), label);
        assert_eq!(rendered.children.len(), 1);
    }
}
