//! Verify structured accordion rendering, styles, icons, and disabled state.

use foundation_ui::components::{
    navigation::{Accordion, AccordionItem, AccordionSize, AccordionStyle},
    Button,
};
use foundation_ui_traits::Html;

fn attribute<'a>(node: &'a Html, name: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(key, _)| key.name() == Some(name))
        .map(|(_, value)| &**value)
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attribute(node, "id") == Some(id) {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|child| find_by_id(child, id))
}

#[test]
fn structured_accordion_renders_dividers_chevrons_and_panels() {
    let mut accordion = Accordion::new("faq", false)
        .with_size(AccordionSize::Large)
        .with_style(AccordionStyle::Bordered)
        .with_icons(true)
        .with_icon_assets("/assets/", ".svg");
    accordion.toggle_key("first");

    let items = vec![
        AccordionItem::section("first", Button::new("faq-first", "First", "act"), "First")
            .with_icon("info")
            .with_answer("First answer"),
        AccordionItem::section(
            "second",
            Button::new("faq-second", "Second", "act"),
            "Second",
        )
        .with_enabled(false)
        .with_answer("Hidden answer"),
    ];

    let tree = accordion.render(&items);
    assert_eq!(attribute(&tree, "id"), Some("faq"));
    assert_eq!(
        attribute(&tree, "class"),
        Some("accordion-group accordion-border")
    );
    // header1, body1, divider, header2, body2
    assert_eq!(tree.children.len(), 5);
    let divider_class = attribute(&tree.children[2], "class").expect("Divider class");
    assert!(divider_class.contains("separator"));
    assert!(divider_class.contains("accordion-divider"));

    let first_button = find_by_id(&tree, "faq-first").expect("First trigger exists");
    assert_eq!(attribute(first_button, "expanded"), Some("true"));
    assert_eq!(
        attribute(first_button, "class"),
        Some("accordion-header accordion-header-Large button-with-content-trigger")
    );

    let first_icon = find_by_id(&tree, "faq-first-icon").expect("Leading icon rendered");
    assert_eq!(attribute(first_icon, "source"), Some("/assets/info.svg"));

    let first_chevron = find_by_id(&tree, "faq-first-chevron").expect("Open chevron rendered");
    assert_eq!(
        attribute(first_chevron, "source"),
        Some("/assets/chevron-up.svg")
    );

    let first_body = find_by_id(&tree, "faq-first-body").expect("Open body rendered");
    assert_eq!(
        attribute(first_body, "class"),
        Some("accordion-slide accordion-open accordion-wide accordion-body-Large")
    );
    assert!(find_by_id(&tree, "faq-first-answer").is_some());

    // Disabled second item hides its chevron and closes its body.
    assert!(find_by_id(&tree, "faq-second-chevron").is_none());
    let second_body = find_by_id(&tree, "faq-second-body").expect("Closed body placeholder");
    assert_eq!(
        attribute(second_body, "class"),
        Some("accordion-slide accordion-closed")
    );
}

#[test]
fn framed_accordion_wraps_icon_tiles_and_blocks_disabled_toggles() {
    let mut accordion = Accordion::new("settings", false)
        .with_size(AccordionSize::Custom)
        .with_style(AccordionStyle::Framed)
        .with_icons(true)
        .with_icon_tiles(true)
        .with_bold_titles(true)
        .with_muted_answers(true);
    let badge = Html::view_element("Text", vec![("id".into(), "new-tag".into())], false);
    let items = vec![
        AccordionItem::section(
            "account",
            Button::new("settings-account", "Account", "act"),
            "Account",
        )
        .with_icon("settings")
        .with_badge(badge)
        .with_answer("Manage preferences"),
    ];

    assert!(accordion.toggle(&items, "account"));
    assert!(accordion.is_open("account"));

    let tree = accordion.render(&items);
    assert_eq!(
        attribute(&tree, "class"),
        Some("accordion-group accordion-rim")
    );
    assert_eq!(
        attribute(&tree.children[0], "class"),
        Some("accordion-wide accordion-border")
    );
    assert!(find_by_id(&tree, "settings-account-tile").is_some());
    assert!(find_by_id(&tree, "new-tag").is_some());
    assert_eq!(
        attribute(
            find_by_id(&tree, "settings-account-title").expect("Title rendered"),
            "class"
        ),
        Some("accordion-heading accordion-bold")
    );
    assert_eq!(
        attribute(
            find_by_id(&tree, "settings-account-answer").expect("Answer rendered"),
            "class"
        ),
        Some("accordion-answer accordion-muted")
    );

    accordion.set_disabled(true);
    assert!(accordion.is_disabled());
    assert!(!accordion.toggle(&items, "account"));
    assert!(accordion.is_open("account"));
}

#[test]
fn accordion_size_parses_case_insensitively() {
    assert_eq!(AccordionSize::from_label("xsmall"), Some(AccordionSize::XSmall));
    assert_eq!(AccordionSize::from_label("Medium"), Some(AccordionSize::Medium));
    assert_eq!(AccordionSize::from_label("CUSTOM"), Some(AccordionSize::Custom));
    assert_eq!(AccordionSize::from_label("huge"), None);
}
