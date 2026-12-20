//! Check the supplied message content and the order of its reactions.
use foundation_ui::components::{messages::Bubble, Button};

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
