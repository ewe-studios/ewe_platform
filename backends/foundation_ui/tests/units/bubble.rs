//! Check the supplied message content and the order of its reactions.
use foundation_ui::components::{
    messages::{Bubble, BubbleAlignment, Message, MessageScroller, MessageScrollerRow},
    visuals::Avatar,
    Button,
};
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

#[test]
fn rich_messages_keep_the_supplied_content_and_reactions_in_order() {
    let content = Button::new("file", "Download", "host:download").render(true);
    let like = Button::new("like", "Like", "host:like").render(true);
    let save = Button::new("save", "Save", "host:save").render(true);
    let message = Bubble::rich("request", content.clone())
        .class("incoming")
        .with_reaction(like.clone())
        .with_reaction(save.clone())
        .render();
    assert_eq!(message.children, [content, like, save]);
    assert!(message
        .attributes
        .iter()
        .any(|(key, value)| key.name() == Some("class") && &**value == "incoming"));
}

#[test]
fn avatar_supports_explicit_initials_without_losing_accessible_name() {
    let avatar = Avatar::new("msg-avatar", "Alice")
        .with_initials("AL")
        .render(None);
    assert_eq!(attr(&avatar, "id"), Some("msg-avatar"));
    assert_eq!(attr(&avatar, "a11y_label"), Some("Alice"));
    assert_eq!(avatar.children[0].text.as_deref(), Some("AL"));
}

#[test]
fn structured_message_places_avatar_after_bubbles_when_outgoing_and_supports_grouping() {
    let avatar = Avatar::new("yo-avatar", "You")
        .with_initials("YO")
        .render(None);
    let bubble = Bubble::new("msg-b", "Sure")
        .with_alignment(BubbleAlignment::Outgoing)
        .render();
    let msg = Message::new("msg-out", "You")
        .with_alignment(BubbleAlignment::Outgoing)
        .with_avatar(avatar)
        .with_bubble(bubble)
        .with_footer(Html::view_element(
            "Text",
            vec![("id".into(), "msg-footer".into())],
            false,
        ))
        .render();
    assert_eq!(attr(&msg, "align"), Some("end"));
    let col = &msg.children[0];
    let body_row = &col.children[1];
    assert_eq!(attr(body_row, "axis"), Some("horizontal"));
    assert_eq!(attr(body_row, "align"), Some("end"));
    assert_eq!(attr(&body_row.children[1], "id"), Some("yo-avatar"));
    assert_eq!(attr(&col.children[2], "id"), Some("msg-footer"));

    let second = Message::new("msg-grouped", "")
        .with_empty_avatar("msg-spacer", "msg-avatar-spacer")
        .without_header()
        .with_bubble(Bubble::new("msg-b2", "Follow-up").render())
        .render();
    let group = Message::group("msg-group", "8", [msg, second]);
    assert_eq!(attr(&group, "id"), Some("msg-group"));
    assert_eq!(attr(&group, "spacing"), Some("8"));
    assert_eq!(group.children.len(), 2);
}

#[test]
fn message_scroller_tracks_dividers_jumps_and_tail_state() {
    let mut scroller = MessageScroller::from_rows(
        "conv",
        (1..=4).map(|i| MessageScrollerRow::text(format!("r-{i}"), format!("Row {i}"))),
    )
    .with_viewport_action("host:viewport")
    .with_scroll_classes("ms-fade");
    assert!(scroller.insert_row_before("r-3", MessageScrollerRow::text("unread", "Unread")));
    assert_eq!(scroller.index_of("unread"), Some(2));
    assert!(scroller.is_following_tail());
    scroller.set_scrolled_up(true);
    assert!(!scroller.is_following_tail());
    assert!(scroller.jump_to_key("r-2"));
    assert!(!scroller.is_following_tail());
    scroller.jump_to_end();
    assert!(scroller.is_following_tail());

    let rendered = scroller.render();
    let class = attr(&rendered, "class").unwrap();
    assert!(class.contains("preserve-viewport"));
    assert!(class.contains("scroll-at-tail"));
    assert!(class.contains("scroll-jump-end-"));
    assert!(class.contains("ms-fade"));
    assert_eq!(attr(&rendered, "ewe:on:viewport"), Some("host:viewport"));
}
