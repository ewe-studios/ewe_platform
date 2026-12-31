//! Verify `Avatar`, `AvatarSize`, `AvatarGroup`, and `avatar_initials` without a host.

use std::num::NonZeroUsize;

use foundation_ui::{
    components::visuals::{Avatar, AvatarGroup, AvatarSize, DrawingCommand, DrawingMark},
    shared::avatar::avatar_initials,
};
use foundation_ui_traits::Html;

fn tag_name(node: &Html) -> Option<&str> {
    node.tag.as_ref().and_then(|tag| tag.name())
}

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn has_class(node: &Html, expected: &str) -> bool {
    attr(node, "class").is_some_and(|classes| classes.split_whitespace().any(|c| c == expected))
}

fn text_content(node: &Html) -> String {
    let mut out = String::new();
    if let Some(text) = &node.text {
        out.push_str(text.as_ref());
    }
    for child in &node.children {
        out.push_str(&text_content(child));
    }
    out
}

fn sample_mark(name: &str) -> Vec<DrawingMark> {
    vec![DrawingMark {
        name: name.to_owned(),
        color: 0xFFFF_FFFF,
        stroke_width: 0.05,
        commands: vec![
            DrawingCommand::Move([0.2, 0.2]),
            DrawingCommand::Line([0.8, 0.8]),
        ],
    }]
}

#[test]
fn avatar_initials_derives_first_last_single_unicode_and_empty_fallback() {
    assert_eq!(avatar_initials("Jason Lee"), "JL");
    assert_eq!(avatar_initials("Ada"), "A");
    assert_eq!(avatar_initials("Ada Byron Lovelace"), "AL");
    assert_eq!(avatar_initials("  ada   lee  "), "AL");
    assert_eq!(avatar_initials(""), "•");
    assert_eq!(avatar_initials("   \t\n  "), "•");
    assert_eq!(avatar_initials("élan ñandú"), "ÉÑ");
}

#[test]
fn avatar_size_default_and_classes_match_scale() {
    assert_eq!(AvatarSize::default(), AvatarSize::Medium);
    assert_eq!(AvatarSize::XSmall.class(), "avatar-xs");
    assert_eq!(AvatarSize::Small.class(), "avatar-sm");
    assert_eq!(AvatarSize::Medium.class(), "avatar-md");
    assert_eq!(AvatarSize::Large.class(), "avatar-lg");

    assert_eq!(AvatarSize::XSmall.overlap_class(), "avatar-overlap-xs");
    assert_eq!(AvatarSize::Small.overlap_class(), "avatar-overlap-sm");
    assert_eq!(AvatarSize::Medium.overlap_class(), "avatar-overlap-md");
    assert_eq!(AvatarSize::Large.overlap_class(), "avatar-overlap-lg");

    assert_eq!(AvatarSize::XSmall.diameter(), 16);
    assert_eq!(AvatarSize::Small.diameter(), 24);
    assert_eq!(AvatarSize::Medium.diameter(), 48);
    assert_eq!(AvatarSize::Large.diameter(), 80);
}

#[test]
fn avatar_renders_image_when_source_is_present() {
    let view = Avatar::new("avatar-jason", "Jason Lee")
        .with_size(AvatarSize::Large)
        .with_utility_classes("avatar-style")
        .with_fallback_icon(sample_mark("unused"))
        .render(Some("/explorer-media/avatar-jason.png".into()));

    assert_eq!(tag_name(&view), Some("Image"));
    assert_eq!(attr(&view, "id"), Some("avatar-jason"));
    assert_eq!(attr(&view, "a11y_label"), Some("Jason Lee"));
    assert_eq!(
        attr(&view, "source"),
        Some("/explorer-media/avatar-jason.png")
    );
    assert!(has_class(&view, "avatar"));
    assert!(has_class(&view, "avatar-lg"));
    assert!(has_class(&view, "avatar-style"));
}

#[test]
fn avatar_renders_initials_and_custom_initials_without_source() {
    let derived = Avatar::new("avatar-derived", "Jason Lee")
        .with_size(AvatarSize::Medium)
        .with_utility_classes("avatar-initials")
        .render(None);

    assert_eq!(tag_name(&derived), Some("Text"));
    assert_eq!(attr(&derived, "id"), Some("avatar-derived"));
    assert_eq!(attr(&derived, "a11y_label"), Some("Jason Lee"));
    assert!(has_class(&derived, "avatar"));
    assert!(has_class(&derived, "avatar-fallback"));
    assert!(has_class(&derived, "avatar-md"));
    assert!(has_class(&derived, "avatar-initials"));
    assert_eq!(text_content(&derived), "JL");

    let overridden = Avatar::new("avatar-custom", "Jason Lee")
        .with_initials("JSL")
        .with_utility_classes("")
        .render(None);

    assert_eq!(attr(&overridden, "a11y_label"), Some("Jason Lee"));
    assert_eq!(text_content(&overridden), "JSL");
    assert_eq!(attr(&overridden, "class"), Some("avatar avatar-fallback"));
}

#[test]
fn avatar_renders_inline_fallback_icon_and_falls_back_on_empty_marks() {
    let icon = Avatar::new("avatar-user", "User")
        .with_size(AvatarSize::Small)
        .with_fallback_icon(sample_mark("user-outline"))
        .render(None);

    assert_eq!(tag_name(&icon), Some("DrawingSurface"));
    assert_eq!(attr(&icon, "id"), Some("avatar-user"));
    assert_eq!(attr(&icon, "a11y_label"), Some("User"));
    assert!(has_class(&icon, "icon"));
    assert!(has_class(&icon, "avatar-placeholder"));
    assert!(has_class(&icon, "avatar-sm"));
    assert_eq!(attr(&icon, "width"), Some("24"));
    assert_eq!(attr(&icon, "height"), Some("24"));
    assert!(attr(&icon, "drawing").is_some());

    let medium_icon = Avatar::new("avatar-building", "Building")
        .with_size(AvatarSize::Medium)
        .with_fallback_icon(sample_mark("building-outline"))
        .render(None);
    assert_eq!(attr(&medium_icon, "width"), Some("48"));
    assert_eq!(attr(&medium_icon, "height"), Some("48"));

    // Empty marks fail drawing validation and fall back to initials text.
    let empty_marks = Avatar::new("avatar-empty-marks", "Ada Lee")
        .with_fallback_icon(Vec::new())
        .render(None);
    assert_eq!(tag_name(&empty_marks), Some("Text"));
    assert_eq!(text_content(&empty_marks), "AL");
}

#[test]
fn avatar_group_enforces_limit_overflow_ellipsis_overlap_and_reversal() {
    let members = [
        ("m1", "Ada Lee", Some("/a.png")),
        ("m2", "Ben Ray", None),
        ("m3", "Cam Wu", None),
        ("m4", "Dan Yu", None),
        ("m5", "Eve Jin", None),
    ]
    .map(|(id, name, src)| (Avatar::new(id, name), src.map(Into::into)));

    let limited = AvatarGroup::new("team-group", NonZeroUsize::new(3).unwrap())
        .with_size(AvatarSize::Medium)
        .with_overlap()
        .with_reversed()
        .with_ellipsis("team-ellipsis")
        .with_overflow("team-overflow")
        .with_utility_classes("avatar-portraits")
        .render(&members);

    assert_eq!(tag_name(&limited), Some("Stack"));
    assert_eq!(attr(&limited, "id"), Some("team-group"));
    assert_eq!(attr(&limited, "axis"), Some("horizontal"));
    assert!(has_class(&limited, "avatar-group"));
    assert!(has_class(&limited, "avatar-portraits"));

    // Reversed order puts ellipsis first, then m3, m2, m1.
    let ids: Vec<_> = limited
        .children
        .iter()
        .filter_map(|child| attr(child, "id"))
        .collect();
    assert_eq!(ids, vec!["team-ellipsis", "m3", "m2", "m1"]);

    // Ellipsis takes precedence over overflow and inherits group size.
    let ellipsis = &limited.children[0];
    assert!(has_class(ellipsis, "avatar-dots"));
    assert!(has_class(ellipsis, "avatar-md"));
    assert_eq!(text_content(ellipsis), "⋯");

    // Overlap applies to members after index 0 (m2 and m3), not m1.
    assert!(has_class(&limited.children[1], "avatar-overlap-md"));
    assert!(has_class(&limited.children[2], "avatar-overlap-md"));
    assert!(!has_class(&limited.children[3], "avatar-overlap-md"));
}

#[test]
fn avatar_group_propagates_group_fallback_icon_and_preserves_member_overrides() {
    let members = [
        (Avatar::new("default-member", "One"), None),
        (
            Avatar::new("sized-member", "Two")
                .with_size(AvatarSize::Large)
                .with_fallback_icon(sample_mark("member-own")),
            None,
        ),
    ];

    let group = AvatarGroup::new("icon-group", NonZeroUsize::new(2).unwrap())
        .with_size(AvatarSize::Small)
        .with_fallback_icon(sample_mark("group-default"))
        .with_ellipsis("unused-ellipsis")
        .render(&members);

    // No overflow when member count equals limit.
    assert_eq!(group.children.len(), 2);

    let first = &group.children[0];
    assert_eq!(tag_name(first), Some("DrawingSurface"));
    assert!(has_class(first, "avatar-sm"));

    let second = &group.children[1];
    assert_eq!(tag_name(second), Some("DrawingSurface"));
    assert!(has_class(second, "avatar-lg"));
}
