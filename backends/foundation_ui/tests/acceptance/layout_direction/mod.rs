//! Verify `LayoutDirection` reading direction toggles, labels, and attribute application.

use foundation_ui::components::language::LayoutDirection;
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn attr_count(node: &Html, key: &str) -> usize {
    node.attributes
        .iter()
        .filter(|(name, _)| name.name() == Some(key))
        .count()
}

#[test]
fn layout_direction_reports_flags_strings_and_toggle_labels() {
    let ltr = LayoutDirection::LeftToRight;
    assert!(!ltr.is_rtl());
    assert_eq!(ltr.as_str(), "ltr");
    assert_eq!(ltr.status_label(), "Left to right");
    assert_eq!(ltr.toggle_button_label(), "Switch to Right to Left");

    let rtl = ltr.toggle();
    assert_eq!(rtl, LayoutDirection::RightToLeft);
    assert!(rtl.is_rtl());
    assert_eq!(rtl.as_str(), "rtl");
    assert_eq!(rtl.status_label(), "Right to left");
    assert_eq!(rtl.toggle_button_label(), "Switch to Left to Right");

    assert_eq!(rtl.toggle(), LayoutDirection::LeftToRight);
}

#[test]
fn layout_direction_apply_sets_and_replaces_lang_and_dir_without_duplication() {
    let mut base = Html::view_element(
        "Stack",
        vec![
            ("id".into(), "dir-root".into()),
            ("class".into(), "kit-dir-form-root".into()),
        ],
        false,
    );
    base.children.push(Html::view_element(
        "Text",
        vec![("id".into(), "child-a".into())],
        false,
    ));

    let ltr = LayoutDirection::LeftToRight.apply(base, "en");
    assert_eq!(attr(&ltr, "id"), Some("dir-root"));
    assert_eq!(attr(&ltr, "class"), Some("kit-dir-form-root"));
    assert_eq!(attr(&ltr, "lang"), Some("en"));
    assert_eq!(attr(&ltr, "dir"), Some("ltr"));
    assert_eq!(attr_count(&ltr, "lang"), 1);
    assert_eq!(attr_count(&ltr, "dir"), 1);
    assert_eq!(ltr.children.len(), 1);
    assert_eq!(attr(&ltr.children[0], "id"), Some("child-a"));

    let rtl = LayoutDirection::RightToLeft.apply(ltr, "ar");
    assert_eq!(attr(&rtl, "id"), Some("dir-root"));
    assert_eq!(attr(&rtl, "class"), Some("kit-dir-form-root"));
    assert_eq!(attr(&rtl, "lang"), Some("ar"));
    assert_eq!(attr(&rtl, "dir"), Some("rtl"));
    assert_eq!(attr_count(&rtl, "lang"), 1);
    assert_eq!(attr_count(&rtl, "dir"), 1);
    assert_eq!(rtl.children.len(), 1);
    assert_eq!(attr(&rtl.children[0], "id"), Some("child-a"));
}
