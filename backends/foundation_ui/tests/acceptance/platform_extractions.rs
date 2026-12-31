//! Verify platform-aware component options extracted from Explorer panels.

use std::num::NonZeroUsize;

use foundation_ui::{
    components::{
        fields::FOCUS_ON_UPDATE_CLASS,
        navigation::{Accordion, AccordionIconAssets, AccordionItem},
        visuals::{Avatar, AvatarGroup, AvatarGroupOverflowScroll, AvatarSize},
        Button, Checkbox, CheckboxLabelPlacement, CheckboxSize, Switch, SwitchColor,
        SwitchLabelPlacement, SwitchSize,
    },
    shared::ui_base::{CheckState, SwitchState},
};
use foundation_ui_traits::Html;

fn tag(node: &Html) -> Option<&str> {
    node.tag.as_ref().and_then(|t| t.name())
}

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn classes(node: &Html) -> Vec<&str> {
    attr(node, "class").map_or_default(|value| value.split_ascii_whitespace().collect())
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_by_id(child, id))
}

#[test]
fn checkbox_label_placement_orders_children_and_applies_row_classes() {
    assert_eq!(
        CheckboxLabelPlacement::for_native(true),
        CheckboxLabelPlacement::Trailing
    );
    assert_eq!(
        CheckboxLabelPlacement::for_native(false),
        CheckboxLabelPlacement::Leading
    );

    let hidden = Checkbox::new("cb-hidden", "Notes", "act")
        .with_size(CheckboxSize::Medium)
        .render(CheckState::Unchecked, true);
    assert_eq!(tag(&hidden), Some("Checkbox"));
    assert!(hidden.children.is_empty());

    let inline = Checkbox::new("cb-inline", "Locked file", "act")
        .with_label_placement(CheckboxLabelPlacement::Inline)
        .render(CheckState::Checked, false);
    assert_eq!(tag(&inline), Some("Checkbox"));
    assert_eq!(inline.children.len(), 1);
    assert_eq!(inline.children[0].text.as_deref(), Some("Locked file"));

    let leading = Checkbox::new("cb-lead", "All files", "act")
        .with_label_placement(CheckboxLabelPlacement::Leading)
        .render(CheckState::Indeterminate, true);
    assert_eq!(tag(&leading), Some("Stack"));
    assert_eq!(attr(&leading, "axis"), Some("horizontal"));
    assert_eq!(attr(&leading, "align"), Some("center"));
    assert_eq!(attr(&leading, "spacing"), Some("10"));
    assert_eq!(attr(&leading, "class"), None);
    assert_eq!(tag(&leading.children[0]), Some("Text"));
    assert_eq!(tag(&leading.children[1]), Some("Checkbox"));

    let trailing = Checkbox::new("cb-trail", "All files", "act")
        .with_label_placement(CheckboxLabelPlacement::Trailing)
        .with_row_classes("explorer-preview-checkbox-row")
        .render(CheckState::Checked, true);
    assert_eq!(tag(&trailing), Some("Stack"));
    assert_eq!(
        attr(&trailing, "class"),
        Some("explorer-preview-checkbox-row")
    );
    assert_eq!(tag(&trailing.children[0]), Some("Checkbox"));
    assert_eq!(tag(&trailing.children[1]), Some("Text"));
}

#[test]
fn checkbox_inline_link_help_preserves_ids_and_order() {
    let link = Button::new("checkbox-terms-link", "terms of service", "act")
        .as_link("terms")
        .render(true);
    let help = Checkbox::render_inline_link_help(
        "checkbox-terms-help",
        "checkbox-terms-before",
        "Read the",
        link,
        "checkbox-terms-after",
        "before continuing.",
    );
    assert_eq!(tag(&help), Some("Stack"));
    assert_eq!(attr(&help, "id"), Some("checkbox-terms-help"));
    assert_eq!(attr(&help, "spacing"), Some("4"));
    assert_eq!(help.children.len(), 3);
    assert_eq!(attr(&help.children[0], "id"), Some("checkbox-terms-before"));
    assert_eq!(attr(&help.children[1], "id"), Some("checkbox-terms-link"));
    assert_eq!(attr(&help.children[2], "id"), Some("checkbox-terms-after"));
}

#[test]
fn switch_label_placement_orders_label_and_applies_classes() {
    assert_eq!(
        SwitchLabelPlacement::for_web(true),
        SwitchLabelPlacement::Leading
    );
    assert_eq!(
        SwitchLabelPlacement::for_web(false),
        SwitchLabelPlacement::Trailing
    );

    let state = SwitchState {
        checked: true,
        enabled: true,
    };
    let bare = Switch::new("sw-bare", "Updates", "act")
        .without_label()
        .render(state);
    assert_eq!(tag(&bare), Some("Toggle"));

    let leading = Switch::new("sw-web", "Transcribe", "act")
        .with_size(SwitchSize::Medium)
        .with_color(SwitchColor::Neutral)
        .without_label()
        .with_label_placement(SwitchLabelPlacement::Leading)
        .render(state);
    assert_eq!(tag(&leading), Some("Stack"));
    assert_eq!(attr(&leading, "spacing"), Some("10"));
    assert_eq!(tag(&leading.children[0]), Some("Text"));
    assert_eq!(attr(&leading.children[0], "class"), None);
    assert_eq!(tag(&leading.children[1]), Some("Toggle"));

    let trailing = Switch::new("sw-native", "Transcribe", "act")
        .with_size(SwitchSize::Medium)
        .with_color(SwitchColor::Neutral)
        .without_label()
        .with_label_placement(SwitchLabelPlacement::Trailing)
        .with_label_classes("kit-switch-long-label")
        .render(state);
    assert_eq!(tag(&trailing), Some("Stack"));
    assert_eq!(attr(&trailing, "spacing"), Some("8"));
    assert_eq!(tag(&trailing.children[0]), Some("Toggle"));
    assert_eq!(tag(&trailing.children[1]), Some("Text"));
    assert_eq!(
        attr(&trailing.children[1], "class"),
        Some("kit-switch-long-label")
    );
}

#[test]
fn accordion_icon_asset_mode_resolves_bare_and_affixed_paths() {
    let items = [AccordionItem::section(
        "accessible",
        Button::new("acc-accessible", "Is it accessible?", "act"),
        "Is it accessible?",
    )
    .with_icon("info")
    .with_answer("Yes.")];

    let native = Accordion::new("acc-native", false)
        .with_icons(true)
        .with_icon_asset_mode(AccordionIconAssets::for_web_assets(
            false,
            "/explorer-media/",
            ".svg",
        ))
        .render(&items);
    let native_icon = find_by_id(&native, "acc-accessible-icon").expect("native icon");
    let native_chevron = find_by_id(&native, "acc-accessible-chevron").expect("native chevron");
    assert_eq!(attr(native_icon, "source"), Some("info"));
    assert_eq!(attr(native_chevron, "source"), Some("chevron-down"));

    let web = Accordion::new("acc-web", false)
        .with_icons(true)
        .with_icon_asset_mode(AccordionIconAssets::for_web_assets(
            true,
            "/explorer-media/",
            ".svg",
        ))
        .render(&items);
    let web_icon = find_by_id(&web, "acc-accessible-icon").expect("web icon");
    let web_chevron = find_by_id(&web, "acc-accessible-chevron").expect("web chevron");
    assert_eq!(attr(web_icon, "source"), Some("/explorer-media/info.svg"));
    assert_eq!(
        attr(web_chevron, "source"),
        Some("/explorer-media/chevron-down.svg")
    );
}

#[test]
fn avatar_group_overflow_scroll_wraps_only_at_or_above_min_size() {
    let members = [
        (Avatar::new("av-1", "Ada"), None),
        (Avatar::new("av-2", "Grace"), None),
        (Avatar::new("av-3", "Linus"), None),
    ];
    let scroll = AvatarGroupOverflowScroll {
        scroll_id: "avatar-limited-scroll".into(),
        scroll_classes: "avatar-group-scroll".into(),
        row_class: Some("avatar-large-row".into()),
        min_size: AvatarSize::Large,
    };

    let medium = AvatarGroup::new("avatar-limited", NonZeroUsize::new(2).expect("nonzero"))
        .with_size(AvatarSize::Medium)
        .with_utility_classes("avatar-portraits")
        .with_overflow_scroll(scroll.clone())
        .render(&members);
    assert_eq!(tag(&medium), Some("Stack"));
    assert_eq!(attr(&medium, "id"), Some("avatar-limited"));
    assert!(!classes(&medium).contains(&"avatar-large-row"));

    let large = AvatarGroup::new("avatar-limited", NonZeroUsize::new(2).expect("nonzero"))
        .with_size(AvatarSize::Large)
        .with_utility_classes("avatar-portraits")
        .with_overflow_scroll(scroll.clone())
        .render(&members);
    assert_eq!(tag(&large), Some("Scroll"));
    assert_eq!(attr(&large, "id"), Some("avatar-limited-scroll"));
    assert_eq!(attr(&large, "class"), Some("avatar-group-scroll"));
    assert_eq!(large.children.len(), 1);
    assert_eq!(attr(&large.children[0], "id"), Some("avatar-limited"));
    assert!(classes(&large.children[0]).contains(&"avatar-large-row"));

    let disabled_scroll =
        AvatarGroup::new("avatar-limited", NonZeroUsize::new(2).expect("nonzero"))
            .with_size(AvatarSize::Large)
            .with_utility_classes("avatar-portraits")
            .with_overflow_scroll_when(false, scroll)
            .render(&members);
    assert_eq!(tag(&disabled_scroll), Some("Stack"));
    assert!(!classes(&disabled_scroll).contains(&"avatar-large-row"));
}

#[test]
fn button_with_focus_on_update_appends_focus_class() {
    let bare = Button::new("btn-save", "Save", "act")
        .with_focus_on_update()
        .render(true);
    assert!(classes(&bare).contains(&FOCUS_ON_UPDATE_CLASS));

    let styled = Button::new("btn-finish", "Finish", "act")
        .with_utility_classes("primary-btn")
        .with_focus_on_update()
        .render(true);
    let styled_classes = classes(&styled);
    assert!(styled_classes.contains(&"primary-btn"));
    assert!(styled_classes.contains(&FOCUS_ON_UPDATE_CLASS));
}
