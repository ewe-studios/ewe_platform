//! Unit tests for `Bubble`, `Button`, `CancelButton`, and `Dialog` helpers.

use foundation_ui::components::{
    messages::{Bubble, BubbleAlignment, BubbleReactionEdge},
    Button, CancelButton, Dialog,
};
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

fn text_content(node: &Html) -> Option<&str> {
    node.children.iter().find_map(|child| child.text.as_deref())
}

fn text_node(id: &str, content: &str) -> Html {
    let mut node = Html::view_element("Text", vec![("id".into(), String::from(id).into())], false);
    let mut text = Html::new();
    text.text = Some(String::from(content).into());
    node.children.push(text);
    node
}

#[test]
fn bubble_alignment_group_reaction_bar_and_tooltip() {
    let incoming = Bubble::new("msg-in", "Hello")
        .class("bubble-surface bubble-muted")
        .with_alignment(BubbleAlignment::Incoming)
        .render();
    assert_eq!(
        attr(&incoming, "class"),
        Some("bubble-surface bubble-muted")
    );

    let outgoing = Bubble::new("msg-out", "Hi back")
        .class("bubble-surface bubble-dark")
        .with_alignment(BubbleAlignment::Outgoing)
        .render();
    assert_eq!(
        attr(&outgoing, "class"),
        Some("bubble-surface bubble-dark bubble-out")
    );

    let grouped = Bubble::group("8", [incoming, outgoing]);
    assert_eq!(attr(&grouped, "class"), Some("example-block"));
    assert_eq!(attr(&grouped, "spacing"), Some("8"));
    assert_eq!(grouped.children.len(), 2);

    let like = Button::new("like-btn", "Like message", "host:like")
        .with_face("👍 2")
        .render(true);
    assert_eq!(attr(&like, "a11y_label"), Some("Like message"));
    assert_eq!(text_content(&like), Some("👍 2"));

    let tipped = Bubble::reaction_tooltip(
        "like-pill",
        "like-tooltip",
        "Like message",
        BubbleReactionEdge::Bottom,
        like,
    );
    assert_eq!(attr(&tipped, "class"), Some("bubble-bottom"));
    let pill = find_by_id(&tipped, "like-pill").expect("Reaction pill exists");
    assert_eq!(attr(pill, "class"), Some("bubble-pill"));
    let tip = find_by_id(&tipped, "like-tooltip").expect("Reaction tooltip exists");
    let tip_class = attr(tip, "class").expect("Tooltip class exists");
    assert!(tip_class.contains("tooltip"));
    assert!(tip_class.contains("desktop-overlay-trigger"));
    assert!(tip_class.contains("popup-anchor-like-pill"));

    let top_pill = Bubble::reaction_pill(BubbleReactionEdge::Top, text_node("sparkle", "✨ 1"));
    assert_eq!(attr(&top_pill, "class"), Some("bubble-pill bubble-top"));

    let bar = Bubble::reaction_bar("msg-reactions", "6", [tipped, top_pill]);
    assert_eq!(attr(&bar, "id"), Some("msg-reactions"));
    assert_eq!(attr(&bar, "class"), Some("bubble-reactions"));
    assert_eq!(attr(&bar, "axis"), Some("horizontal"));
    assert_eq!(attr(&bar, "spacing"), Some("6"));
    assert_eq!(bar.children.len(), 2);
}

#[test]
fn bubble_disclosure_composes_collapsible_content() {
    let summary = text_node("review-summary", "Summary line");
    let detail = text_node("review-detail", "Detailed notes");
    let trigger = Button::new("review-toggle", "Show more", "host:toggle")
        .with_utility_classes("bubble-small");
    let face = text_node("review-face", "Show more");

    let closed = Bubble::disclosure(
        "review-surface",
        "review-panel",
        summary.clone(),
        trigger.clone(),
        face.clone(),
        vec![detail.clone()],
        false,
    )
    .class("bubble-surface bubble-muted")
    .render();
    assert_eq!(attr(&closed, "id"), Some("review-surface"));
    assert!(find_by_id(&closed, "review-summary").is_some());
    assert!(find_by_id(&closed, "review-detail").is_none());
    let closed_btn = find_by_id(&closed, "review-toggle").expect("Toggle button exists");
    assert_eq!(attr(closed_btn, "expanded"), Some("false"));

    let open = Bubble::disclosure(
        "review-surface",
        "review-panel",
        summary,
        trigger,
        face,
        vec![detail],
        true,
    )
    .class("bubble-surface bubble-muted")
    .render();
    assert!(find_by_id(&open, "review-detail").is_some());
    let open_btn = find_by_id(&open, "review-toggle").expect("Toggle button exists");
    assert_eq!(attr(open_btn, "expanded"), Some("true"));
}

#[test]
fn button_face_progress_icons_and_joined_group() {
    let cancel = CancelButton::new("close-btn", "Close dialog", "host:close")
        .with_face("×")
        .with_utility_classes("share-close")
        .render(true);
    assert_eq!(cancel.tag, Some("CancelButton".into()));
    assert_eq!(attr(&cancel, "a11y_label"), Some("Close dialog"));
    assert_eq!(attr(&cancel, "class"), Some("share-close"));
    assert_eq!(text_content(&cancel), Some("×"));

    let leading = Button::icon_asset("lead-icon", "/check.svg", 16, "icon-tint");
    assert_eq!(attr(&leading, "width"), Some("16"));
    assert_eq!(attr(&leading, "height"), Some("16"));
    let trailing = Button::icon_asset("trail-icon", "/chevron-down.svg", 14, "icon-tint");
    let icon_btn = Button::new("confirm-btn", "Confirm", "host:confirm").render_with_icons(
        Some(leading),
        None,
        Some(trailing),
        "8",
        "face-row",
        true,
    );
    assert_eq!(attr(&icon_btn, "class"), Some("button-with-content"));
    let face = &icon_btn.children[1];
    assert_eq!(attr(face, "class"), Some("face-row"));
    assert_eq!(attr(face, "axis"), Some("horizontal"));
    assert_eq!(attr(face, "spacing"), Some("8"));
    assert_eq!(face.children.len(), 3);
    assert_eq!(attr(&face.children[0], "id"), Some("lead-icon"));
    assert_eq!(text_content(&face.children[1]), Some("Confirm"));
    assert_eq!(attr(&face.children[2], "id"), Some("trail-icon"));

    let progress = Button::passive("progress-1", "Installing...")
        .with_utility_classes("button-demo button-demo-primary")
        .render_progress(68, 0x1122_3344, 0x5566_7788, "ring-cls");
    assert_eq!(attr(&progress, "id"), Some("progress-1"));
    assert_eq!(
        attr(&progress, "class"),
        Some("button-demo-progress button-demo button-demo-primary")
    );
    let ring = find_by_id(&progress, "progress-1-ring").expect("Progress ring exists");
    assert_eq!(ring.tag, Some("DrawingSurface".into()));
    let drawing = attr(ring, "drawing").expect("Drawing payload exists");
    assert!(drawing.contains("track"));
    assert!(drawing.contains("fill"));

    assert_eq!(Button::group_edge_class(false, 0, 1), "");
    assert_eq!(Button::group_edge_class(false, 0, 3), "joined-left");
    assert_eq!(Button::group_edge_class(false, 1, 3), "joined-center");
    assert_eq!(Button::group_edge_class(false, 2, 3), "joined-right");
    assert_eq!(Button::group_edge_class(true, 0, 3), "joined-top");
    assert_eq!(Button::group_edge_class(true, 1, 3), "joined-middle");
    assert_eq!(Button::group_edge_class(true, 2, 3), "joined-bottom");

    let joined = Button::joined_group(
        true,
        "button-demo-joined",
        [
            (Button::new("one", "One", "host:1"), true),
            (Button::new("two", "Two", "host:2"), true),
            (Button::new("three", "Three", "host:3"), false),
        ],
    );
    assert_eq!(attr(&joined, "axis"), Some("vertical"));
    assert_eq!(attr(&joined, "spacing"), Some("0"));
    assert_eq!(attr(&joined.children[0], "class"), Some("joined-top"));
    assert_eq!(attr(&joined.children[1], "class"), Some("joined-middle"));
    assert_eq!(attr(&joined.children[2], "class"), Some("joined-bottom"));
    assert_eq!(attr(&joined.children[2], "enabled"), Some("false"));
}

#[test]
fn dialog_styles_header_footer_and_sections() {
    let header = Dialog::header("dialog-header", [text_node("dlg-title", "Share file")]);
    assert_eq!(attr(&header, "class"), Some("dialog-header"));
    assert_eq!(attr(&header, "axis"), Some("horizontal"));

    let footer = Dialog::trailing_footer(
        "dialog-actions",
        "dialog-spacer",
        "8",
        [Button::new("ok", "Share", "host:share").render(true)],
    );
    assert_eq!(attr(&footer, "class"), Some("dialog-actions"));
    assert_eq!(attr(&footer.children[0], "class"), Some("dialog-spacer"));
    assert_eq!(attr(&footer.children[1], "axis"), Some("horizontal"));
    assert_eq!(attr(&footer.children[1], "spacing"), Some("8"));

    let modal = Dialog::new("share-modal", "Share file")
        .with_size_class("modal-compact")
        .with_padding_class("modal-padded")
        .with_style_class("modal-rounded")
        .with_utility_classes("modal-extra")
        .render_sections(
            "share-body",
            "share-body-class",
            "14",
            Some(header),
            [text_node("body-copy", "Body content")],
            Some(footer),
        );
    assert_eq!(modal.tag, Some("Modal".into()));
    assert_eq!(attr(&modal, "id"), Some("share-modal"));
    assert_eq!(
        attr(&modal, "class"),
        Some("modal-compact modal-padded modal-rounded modal-extra")
    );
    let body = find_by_id(&modal, "share-body").expect("Dialog body exists");
    assert_eq!(attr(body, "class"), Some("share-body-class"));
    assert_eq!(attr(body, "spacing"), Some("14"));
    assert_eq!(body.children.len(), 3);
}
