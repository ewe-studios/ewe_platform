//! Verify `Message`, `Bubble`, `MessageStyle`, `BubbleGroupPosition`, and `Clipboard` contracts.

use foundation_ui::components::{
    messages::{
        Bubble, BubbleAlignment, BubbleGroupPosition, BubbleReactionEdge, Clipboard, Message,
        MessageStyle, CLIPBOARD_VALUE_CLASS,
    },
    Button,
};
use foundation_ui_traits::Html;

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    let matches_id = node
        .attributes
        .iter()
        .any(|(key, value)| key.name() == Some("id") && value.as_ref() == id);
    if matches_id {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_by_id(child, id))
}

fn has_class(node: &Html, expected: &str) -> bool {
    node.attributes.iter().any(|(key, value)| {
        key.name() == Some("class") && value.as_ref().split_whitespace().any(|c| c == expected)
    })
}

fn attr_value<'a>(node: &'a Html, name: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(key, _)| key.name() == Some(name))
        .map(|(_, value)| value.as_ref())
}

fn collect_text(node: &Html, out: &mut String) {
    if let Some(text) = &node.text {
        out.push_str(text.as_ref());
    }
    for child in &node.children {
        collect_text(child, out);
    }
}

#[test]
fn message_styles_apply_expected_container_and_bubble_tokens() {
    let cases = [
        (
            MessageStyle::Standard,
            BubbleAlignment::Incoming,
            BubbleGroupPosition::Single,
            None,
            None,
            None,
        ),
        (
            MessageStyle::Standard,
            BubbleAlignment::Outgoing,
            BubbleGroupPosition::Last,
            None,
            None,
            None,
        ),
        (
            MessageStyle::IMessage,
            BubbleAlignment::Incoming,
            BubbleGroupPosition::First,
            Some("msg-style-imessage"),
            Some("bubble-imessage-in"),
            Some("bubble-imessage-in-first"),
        ),
        (
            MessageStyle::IMessage,
            BubbleAlignment::Incoming,
            BubbleGroupPosition::Middle,
            Some("msg-style-imessage"),
            Some("bubble-imessage-in"),
            Some("bubble-imessage-in-middle"),
        ),
        (
            MessageStyle::IMessage,
            BubbleAlignment::Incoming,
            BubbleGroupPosition::Last,
            Some("msg-style-imessage"),
            Some("bubble-imessage-in"),
            Some("bubble-imessage-in-last"),
        ),
        (
            MessageStyle::IMessage,
            BubbleAlignment::Outgoing,
            BubbleGroupPosition::Single,
            Some("msg-style-imessage"),
            Some("bubble-imessage-out"),
            Some("bubble-imessage-out-single"),
        ),
        (
            MessageStyle::IMessage,
            BubbleAlignment::Outgoing,
            BubbleGroupPosition::Last,
            Some("msg-style-imessage"),
            Some("bubble-imessage-out"),
            Some("bubble-imessage-out-last"),
        ),
        (
            MessageStyle::AndroidMessages,
            BubbleAlignment::Incoming,
            BubbleGroupPosition::First,
            Some("msg-style-m3"),
            Some("bubble-m3-in"),
            Some("bubble-m3-in-first"),
        ),
        (
            MessageStyle::AndroidMessages,
            BubbleAlignment::Incoming,
            BubbleGroupPosition::Middle,
            Some("msg-style-m3"),
            Some("bubble-m3-in"),
            Some("bubble-m3-in-middle"),
        ),
        (
            MessageStyle::AndroidMessages,
            BubbleAlignment::Incoming,
            BubbleGroupPosition::Last,
            Some("msg-style-m3"),
            Some("bubble-m3-in"),
            Some("bubble-m3-in-last"),
        ),
        (
            MessageStyle::AndroidMessages,
            BubbleAlignment::Outgoing,
            BubbleGroupPosition::Single,
            Some("msg-style-m3"),
            Some("bubble-m3-out"),
            Some("bubble-m3-out-single"),
        ),
        (
            MessageStyle::AndroidMessages,
            BubbleAlignment::Outgoing,
            BubbleGroupPosition::Middle,
            Some("msg-style-m3"),
            Some("bubble-m3-out"),
            Some("bubble-m3-out-middle"),
        ),
    ];

    for (idx, (style, alignment, position, msg_class, bubble_class, corner_class)) in
        cases.into_iter().enumerate()
    {
        let bubble = Bubble::new(format!("b-{idx}"), "Hello")
            .with_alignment(alignment)
            .with_style(style)
            .with_group_position(position)
            .render();
        let rendered = Message::new(format!("m-{idx}"), "Sender")
            .with_alignment(alignment)
            .with_style(style)
            .with_bubble(bubble)
            .render();

        let expected_align = match alignment {
            BubbleAlignment::Incoming => "start",
            BubbleAlignment::Outgoing => "end",
        };
        assert_eq!(attr_value(&rendered, "align"), Some(expected_align));
        if let Some(expected) = msg_class {
            assert!(has_class(&rendered, expected), "Missing {expected}");
        }

        let bubble_node = find_by_id(&rendered, &format!("b-{idx}")).expect("Bubble must exist");
        assert_eq!(
            has_class(bubble_node, "bubble-out"),
            alignment == BubbleAlignment::Outgoing
        );
        if let Some(expected) = bubble_class {
            assert!(
                has_class(bubble_node, "bubble-surface"),
                "Styled bubble must include bubble-surface"
            );
            assert!(has_class(bubble_node, expected), "Missing {expected}");
        }
        if let Some(expected) = corner_class {
            assert!(has_class(bubble_node, expected), "Missing {expected}");
        }
    }
}

#[test]
fn message_structured_slots_preserve_avatar_header_bubbles_actions_and_footer() {
    let avatar = Html::view_element("Stack", vec![("id".into(), "av-1".into())], false);
    let header = Html::view_element("Text", vec![("id".into(), "hdr-1".into())], false);
    let action = Button::passive("act-copy", "Copy").render(true);
    let footer = Html::view_element("Text", vec![("id".into(), "ftr-1".into())], false);

    let msg = Message::new("msg-full", "Alice")
        .with_alignment(BubbleAlignment::Incoming)
        .with_avatar(avatar)
        .with_header(header)
        .with_bubble_gap("16")
        .with_bubble(Bubble::new("b-1", "First").class("bubble-surface").render())
        .with_bubble(
            Bubble::new("b-2", "Second")
                .class("bubble-surface")
                .render(),
        )
        .with_action(action)
        .with_footer(footer)
        .render();

    assert!(has_class(&msg, "msg-row"));
    assert!(has_class(&msg, "msg-in"));
    assert!(find_by_id(&msg, "av-1").is_some());
    assert!(find_by_id(&msg, "hdr-1").is_some());
    assert!(find_by_id(&msg, "b-1-text").is_some());
    assert!(find_by_id(&msg, "b-2-text").is_some());
    assert!(find_by_id(&msg, "act-copy").is_some());
    assert!(find_by_id(&msg, "ftr-1").is_some());

    let spacer_msg = Message::new("msg-spacer", "")
        .with_alignment(BubbleAlignment::Incoming)
        .with_empty_avatar("av-spacer", "msg-avatar-spacer")
        .without_header()
        .with_bubble(Bubble::new("b-3", "Follow-up").render())
        .render();
    let spacer = find_by_id(&spacer_msg, "av-spacer").expect("Empty avatar spacer must exist");
    assert!(has_class(spacer, "msg-avatar-spacer"));

    let grouped = Message::group("grp-1", "4", [msg, spacer_msg]);
    assert!(has_class(&grouped, "msg-group"));
    assert_eq!(attr_value(&grouped, "spacing"), Some("4"));
    assert_eq!(grouped.children.len(), 2);
}

#[test]
fn bubble_reactions_disclosure_and_clipboard_contracts() {
    let like = Button::passive("react-like", "Like")
        .with_face("👍 2")
        .render(true);
    let top_pill = Bubble::reaction_pill(BubbleReactionEdge::Top, like.clone());
    assert!(has_class(&top_pill, "bubble-pill"));
    assert!(has_class(&top_pill, "bubble-top"));

    let bottom_tip = Bubble::reaction_tooltip(
        "react-pill",
        "react-tip",
        "Like this response",
        BubbleReactionEdge::Bottom,
        like,
    );
    assert!(has_class(&bottom_tip, "bubble-bottom"));
    assert!(find_by_id(&bottom_tip, "react-pill").is_some());

    let bar = Bubble::reaction_bar("react-bar", "8", [top_pill]);
    assert!(has_class(&bar, "bubble-reactions"));
    assert_eq!(attr_value(&bar, "axis"), Some("horizontal"));

    let collapsed = Bubble::disclosure(
        "disc-1",
        "disc-panel",
        Html::text("Summary"),
        Button::new("disc-toggle", "Show details", "toggle-disc"),
        Html::text("Show details"),
        vec![Html::text("Hidden detail")],
        false,
    )
    .render();
    let mut collapsed_text = String::new();
    collect_text(&collapsed, &mut collapsed_text);
    assert!(collapsed_text.contains("Summary"));

    let clipboard = Clipboard::new("copy-msg", "Copy message", "copy-action");
    let copy_btn = clipboard.render("Exact copied body");
    assert!(has_class(&copy_btn, CLIPBOARD_VALUE_CLASS));
    assert_eq!(attr_value(&copy_btn, "value"), Some("Exact copied body"));
    let mut captured = String::new();
    clipboard.copy("Exact copied body", |value| captured.push_str(value));
    assert_eq!(captured, "Exact copied body");
}
