//! Check the public desktop Messages controls and document state.

use foundation_core::valtron::valtron_test;
use foundation_ui::components::{
    messages::{Bubble, Clipboard, Diff, DiffLine, Editor, EditorDiff, Message, MessageScroller},
    Button, TextInput,
};
use foundation_ui_runtime::html;

use super::{
    content::{activation_count, clipboard_records, mount, COPY, FEEDBACK},
    dialog::{find, tap},
};

const ACTION: &str = "host:desktop_content_reset";

// WHY: A reaction must publish one action and expose its selected state.
// WHAT: Render the named reaction in a message bubble and activate it.
#[valtron_test]
async fn bubble_exposes_a_named_selected_reaction() {
    let reaction = Button::new("react-like", "Like", FEEDBACK)
        .with_selected(true)
        .render(true);
    let bubble = Bubble::new("reply", "Good morning")
        .with_reaction(reaction)
        .render();
    let (core, mut view, limits) =
        mount(html! { <Stack>{bubble}<Text id="fixture-feedback">Ready</Text></Stack> }).await;
    let bubble = find(view.root(), "reply").expect("Message bubble");
    let reaction = find(bubble, "react-like").expect("Named reaction");
    assert_eq!(reaction.label(), Some("Like"));
    assert_eq!(reaction.tab_selected(), Some(true));
    tap(&core, &mut view, "react-like", &limits).await;
    assert_eq!(
        find(view.root(), "fixture-feedback").and_then(|node| node.text()),
        Some("Action accepted")
    );
    assert_eq!(activation_count(&core), 1);
    assert!(find(view.root(), "reply").is_some());
}

// WHY: A copy request must use the latest editable value.
// WHAT: Dispatch one named desktop action and pass the current value to an injected writer.
#[valtron_test]
async fn clipboard_copies_the_latest_value_once() {
    let clipboard = Clipboard::new("copy-draft", "Copy draft", COPY);
    let rendered = clipboard.render("New draft");
    let (core, mut view, limits) =
        mount(html! { <Stack>{rendered}<Text id="fixture-feedback">Ready</Text></Stack> }).await;
    tap(&core, &mut view, "copy-draft", &limits).await;
    assert_eq!(clipboard_records(&core), ["New draft"]);
    assert_eq!(
        find(view.root(), "fixture-feedback").and_then(|node| node.text()),
        Some("Copied draft")
    );
}

// WHY: Navigation between changes must skip unchanged lines.
// WHAT: Select the second change through the document and decode both change rows.
#[valtron_test]
async fn diff_navigation_skips_unchanged_lines() {
    let mut diff = Diff::new(
        "changes",
        [
            DiffLine::context("Existing"),
            DiffLine::removed("Old"),
            DiffLine::context("Shared"),
            DiffLine::added("New"),
        ],
    );
    assert_eq!(diff.next_change(), Some(1));
    assert_eq!(diff.next_change(), Some(3));
    assert_eq!(diff.current_change(), Some(3));
    assert_eq!(diff.next_change(), None);
    assert_eq!(diff.previous_change(), Some(1));
    let rendered = diff.render();
    let (_, view, _) = mount(html! { <Stack>{rendered}</Stack> }).await;
    let diff = find(view.root(), "changes").unwrap();
    assert_eq!(
        diff.children()
            .iter()
            .map(|line| line.text().unwrap())
            .collect::<Vec<_>>(),
        ["Existing", "Old", "Shared", "New"]
    );
    assert_eq!(diff.children()[1].classes(), "diff-line diff-removed");
}

// WHY: Comparing two revisions requires both panes to follow the same position.
// WHAT: Reveal the same row in both read-only editor panes.
#[valtron_test]
async fn editor_diff_keeps_both_read_only_panes_on_the_same_row() {
    let mut editor = EditorDiff::new("revision", ["Top", "Old"], ["Top", "New"]);
    assert!(editor.reveal(1));
    assert!(!editor.reveal(2));
    let rendered = editor.render();
    let (_, view, _) = mount(html! { <Stack>{rendered}</Stack> }).await;
    assert_eq!(
        find(view.root(), "revision-before").unwrap().text(),
        Some("Old")
    );
    assert_eq!(
        find(view.root(), "revision-after").unwrap().text(),
        Some("New")
    );
    assert!(!find(view.root(), "revision-before").unwrap().is_enabled());
    assert!(!find(view.root(), "revision-after").unwrap().is_enabled());
}

// WHY: Editing text must preserve unicode boundaries and reject edits in read-only mode.
// WHAT: Replace one valid selection, refuse an invalid boundary and decode the new text.
#[valtron_test]
async fn editor_keeps_unicode_text_after_refused_edits() {
    let mut editor = Editor::new("source", "Source", "Café\nBudget", ACTION);
    assert!(!editor.replace(4..5, "e"));
    assert!(editor.replace(3..5, "è"));
    editor.set_read_only(true);
    assert!(!editor.replace(0..3, "Tea"));
    let rendered = editor.render();
    let (_, view, _) = mount(html! { <Stack>{rendered}</Stack> }).await;
    let input = find(view.root(), "source").unwrap();
    assert_eq!(input.kind(), foundation_ui_wire::NodeKind::TEXTAREA);
    assert_eq!(input.value(), Some("Cafè\nBudget"));
    assert!(!input.is_enabled());
    assert!(input.submit_action().is_none());
}

// WHY: A retry must remain associated with its message and leave the draft untouched.
// WHAT: Decode a named retry under its message; activate it independently of the draft.
#[valtron_test]
async fn message_keeps_retry_associated_with_its_named_message() {
    let body = Bubble::new("first-bubble", "Try again later").render();
    let retry = Button::new("reply-retry", "Retry message", FEEDBACK).render(true);
    let message = Message::new("message-12", "Maya Chen")
        .with_bubble(body)
        .with_action(retry)
        .render();
    let draft = TextInput::new("reply-draft", "Reply draft").render("Pending edits");
    let (core, mut view, limits) =
        mount(html! { <Stack>{message}{draft}<Text id="fixture-feedback">Ready</Text></Stack> })
            .await;
    let draft_id = find(view.root(), "reply-draft").unwrap().id();
    let message = find(view.root(), "message-12").unwrap();
    assert_eq!(message.label(), Some("Maya Chen"));
    assert_eq!(
        find(message, "reply-retry").unwrap().label(),
        Some("Retry message")
    );
    tap(&core, &mut view, "reply-retry", &limits).await;
    assert_eq!(activation_count(&core), 1);
    let draft = find(view.root(), "reply-draft").unwrap();
    assert_eq!(draft.id(), draft_id);
    assert_eq!(draft.value(), Some("Pending edits"));
}

// WHY: A streaming response must grow in place while older messages are read.
// WHAT: Prepend earlier rows, append one chunk to an existing message, and preserve the reading key.
#[valtron_test]
async fn message_scroller_preserves_the_reading_key_during_streaming() {
    let mut chat = MessageScroller::new(
        "conversation",
        [
            ("question", "Hello".to_owned()),
            ("answer", "Good".to_owned()),
        ],
    );
    assert!(chat.reading("question"));
    assert!(chat.prepend("earlier", "Previous message"));
    assert!(!chat.prepend("earlier", "Duplicate"));
    assert!(chat.append_chunk("answer", " morning"));
    assert_eq!(chat.reading_key(), Some("question"));
    let rendered = chat.render();
    let (_, view, _) = mount(html! { <Stack>{rendered}</Stack> }).await;
    let chat = find(view.root(), "conversation").unwrap();
    assert_eq!(chat.children().len(), 3);
    assert_eq!(find(chat, "answer").unwrap().text(), Some("Good morning"));
    assert_eq!(chat.children()[1].name(), Some("question"));
}

// WHY: Loading older conversation rows must not shift the visible reading position.
// WHAT: Scroll a simulated desktop viewport, prepend a row, then compare the same named bounds.
#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn message_viewport_preserves_a_named_row_offset_after_prepending() {
    use foundation_ui_native::{
        desktop::{px, size, HeadlessDesktop},
        EventInput,
    };
    use foundation_ui_wire::OwnedFrame;

    let mut messages = MessageScroller::new(
        "conversation",
        (0..20).map(|i| (format!("message-{i}"), format!("Message {i}"))),
    );
    let before = messages.render();
    let (_, view, limits) = mount(html! { <Stack height="90">{before}</Stack> }).await;
    assert!(messages.prepend("earlier", "Previous message"));
    let after = messages.render();
    let (core, _, _) = mount(html! { <Stack height="90">{after}</Stack> }).await;
    let bytes = core
        .trigger(
            "host:desktop_content_fixture".into(),
            EventInput::receiving_view(),
        )
        .await
        .unwrap()
        .unwrap();
    let frame = OwnedFrame::new(bytes, &limits).expect("New desktop view");
    let mut desktop = HeadlessDesktop::open(view, size(px(320.), px(120.)));
    desktop.scroll_to_offset("conversation", px(-78.));
    let before = desktop
        .named_bounds("message-5")
        .expect("Visible named row");
    assert!(before.top() >= px(0.) && before.bottom() <= px(90.));

    desktop
        .apply_frame(&frame, &limits)
        .expect("Replace conversation view");
    assert_eq!(
        desktop
            .named_bounds("message-5")
            .expect("Retained row")
            .top(),
        before.top()
    );
}

// WHY: Streaming must preserve the position of an earlier named row.
// WHAT: Append two chunks to one response, then compare text, identity, and viewport bounds.
#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn catalog_last_column_stream_keeps_the_same_named_reading_position() {
    use foundation_ui_native::{
        desktop::{px, size, HeadlessDesktop},
        EventInput,
    };
    use foundation_ui_wire::OwnedFrame;

    let mut messages = MessageScroller::new(
        "conversation",
        (0..20).map(|i| (format!("message-{i}"), format!("Message {i}"))),
    );
    assert!(messages.reading("message-5"));
    let before = messages.render();
    let (_, view, limits) = mount(html! { <Stack height="90">{before}</Stack> }).await;
    assert!(messages.append_chunk("message-19", " streamed"));
    assert!(messages.append_chunk("message-19", " response"));
    assert_eq!(messages.reading_key(), Some("message-5"));
    let after = messages.render();
    let (core, _, _) = mount(html! { <Stack height="90">{after}</Stack> }).await;
    let bytes = core
        .trigger(
            "host:desktop_content_fixture".into(),
            EventInput::receiving_view(),
        )
        .await
        .unwrap()
        .unwrap();
    let frame = OwnedFrame::new(bytes, &limits).expect("New desktop view");
    let mut shape = view.clone();
    shape.apply_frame(&frame, &limits).unwrap();
    let answer = find(shape.root(), "message-19").unwrap();
    assert_eq!(answer.name(), Some("message-19"));
    assert_eq!(answer.text(), Some("Message 19 streamed response"));
    assert_eq!(
        find(shape.root(), "conversation").unwrap().children().len(),
        20
    );

    let mut desktop = HeadlessDesktop::open(view, size(px(320.), px(120.)));
    desktop.scroll_to_offset("conversation", px(-78.));
    let before = desktop
        .named_bounds("message-5")
        .expect("Visible named row");
    assert!(before.top() >= px(0.) && before.bottom() <= px(90.));

    desktop
        .apply_frame(&frame, &limits)
        .expect("Replace conversation view");
    assert_eq!(
        desktop
            .named_bounds("message-5")
            .expect("Retained row")
            .top(),
        before.top()
    );
}

#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn bubble_positions_follow_reading_direction_and_keep_the_link_out_of_tab_order() {
    use foundation_ui_native::desktop::{px, size, GeneratedTheme, HeadlessDesktop};
    for dir in ["ltr", "rtl"] {
        let first = Bubble::new("first", "Incoming")
            .class("incoming")
            .with_reaction(
                html! { <Stack id="lower" class="lower hover-group" width="38" height="26"/> },
            )
            .render();
        let second = Bubble::rich("second", html! { <Text id="outgoing">Outgoing</Text> })
            .class("outgoing")
            .with_reaction(html! { <Stack id="upper" class="upper" width="38" height="26"/> })
            .render();
        let like = Button::new("like", "Like", FEEDBACK).render(true);
        let guide = Button::new("guide", "Guide", FEEDBACK)
            .with_utility_classes("skip-tab")
            .as_link("guide")
            .render(true);
        let report = Button::new("report", "Open report", FEEDBACK).render(true);
        let fixture = html! {
            <Stack dir={dir} width="400" spacing="32">
                {first}{second}{like}{guide}{report}
            </Stack>
        };
        let (core, view, _) = mount(fixture).await;
        let theme = GeneratedTheme::from_static("", &[]).with_native_manifest(r#"{
            "incoming":{"width":["200","200"],"align-self":["start","start"]},
            "outgoing":{"width":["200","200"],"align-self":["end","end"]},
            "lower":{"position":["absolute-bottom-end","absolute-bottom-end"],"bottom":["-20","-20"],"right":["12","12"]},
            "upper":{"position":["absolute-top-start","absolute-top-start"],"top":["-20","-20"],"left":["12","12"]}
        }"#).unwrap();
        let mut host =
            HeadlessDesktop::open_with_theme(view, Some(core), size(px(400.), px(500.)), theme);
        let [first, second, lower, upper] =
            ["first", "second", "lower", "upper"].map(|id| host.named_bounds(id).unwrap());
        assert_eq!(host.named_text("first-text").as_deref(), Some("Incoming"));
        assert_eq!(host.named_text("outgoing").as_deref(), Some("Outgoing"));
        assert_eq!(lower.bottom() - first.bottom(), px(20.));
        assert_eq!(second.top() - upper.top(), px(20.));
        if dir == "ltr" {
            assert_eq!(first.right(), second.left());
            assert_eq!(first.right() - lower.right(), px(12.));
            assert_eq!(upper.left() - second.left(), px(12.));
        } else {
            assert_eq!(first.left(), second.right());
            assert_eq!(lower.left() - first.left(), px(12.));
            assert_eq!(second.right() - upper.right(), px(12.));
        }
        assert!(host.focus_named("like"));
        host.press_key("tab");
        assert_eq!(host.focused_name().as_deref(), Some("report"));
        assert_eq!(host.take_link_requests().len(), 0);
    }
}

#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn informational_popover_uses_the_trigger_once_for_each_dismissal() {
    use foundation_ui_native::desktop::{point, px, size, HeadlessDesktop};
    for outside in [true, false] {
        let trigger = Button::new("details", "Details", FEEDBACK).render(true);
        let (core, view, _) = mount(html! {
            <Stack>
                {trigger}
                <Stack id="info" class="popover dismiss-on-trigger popup-anchor-details">
                    <Text>Delivery failed</Text>
                </Stack>
                <Text id="fixture-feedback">Ready</Text>
            </Stack>
        })
        .await;
        let mut host =
            HeadlessDesktop::open_with_core(view, Some(core.clone()), size(px(400.), px(400.)));
        assert!(host.focus_named("details"));
        let panel = host.named_bounds("info").unwrap();
        host.pointer_press(panel.center());
        host.pointer_release(panel.center());
        assert_eq!(activation_count(&core), 0);
        assert!(host.focus_named("details"));
        if outside {
            let point = point(px(390.), px(390.));
            host.pointer_press(point);
            host.pointer_release(point);
        } else {
            host.press_key("escape");
        }
        host.redraw();
        assert_eq!(activation_count(&core), 1, "outside {outside}");
    }
}

#[cfg(feature = "desktop-headless-tests")]
mod configured_reply {
    use foundation_core::valtron::valtron_test;
    use foundation_ui::components::{messages::Bubble, Button};
    use foundation_ui_native::{
        desktop::{px, size, DesktopView, GeneratedTheme, HeadlessDesktop},
        NativeCore, NativePlatform,
    };
    use foundation_ui_runtime::{
        action,
        action::{ActionRegistry, ActionResult, Context, Interaction},
        html,
        view::{index_content, ViewIds},
    };
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[action(host)]
    async fn reply_index(ctx: &Context, event: Interaction<()>) -> ActionResult {
        let dir = if event.input_value == "reverse" {
            "rtl"
        } else {
            "ltr"
        };
        let accepted = event.input_value == "accept";
        let count = if accepted { "👍 4" } else { "👍 3" };
        let reaction = Button::new("react", count, "host:reply_react")
            .with_value("reply")
            .with_selected(accepted)
            .with_utility_classes("edge")
            .render(true);
        let reply = Bubble::new("reply", "Good morning")
            .with_reaction(reaction)
            .render();
        index_content(
            ctx,
            html! {
                <Stack dir={dir} width="280">
                    {reply}
                    <Button id="reverse" value="reverse" on:tap={reply_index}>Reverse</Button>
                    <Button id="restore" value="restore" on:tap={reply_index}>Restore</Button>
                    <Button id="accept" value="accept" on:tap={reply_index}>Supply update</Button>
                </Stack>
            },
        )
        .await
    }

    #[action(host)]
    async fn reply_react(ctx: &Context, event: Interaction<()>) -> ActionResult {
        assert_eq!(event.input_value, "reply");
        ctx.get::<AtomicUsize>()
            .unwrap()
            .fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    async fn open(plain: bool) -> (HeadlessDesktop, std::sync::Arc<NativeCore>) {
        let ctx = foundation_core::env::host();
        ctx.store(ViewIds::default());
        ctx.store(AtomicUsize::new(0));
        let mut actions = ActionRegistry::new();
        actions.register(reply_index).unwrap();
        actions.register(reply_react).unwrap();
        let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
        let view = DesktopView::from_action(&core, "host:reply_index".into())
            .await
            .unwrap();
        let viewport = size(px(380.), px(420.));
        let host = if plain {
            HeadlessDesktop::open_with_core(view, Some(core.clone()), viewport)
        } else {
            let theme = GeneratedTheme::from_static("", &[])
                .with_native_manifest(r#"{"edge":{"align-self":["end","end"]}}"#)
                .unwrap();
            HeadlessDesktop::open_with_theme(view, Some(core.clone()), viewport, theme)
        };
        (host, core)
    }

    #[valtron_test]
    async fn only_the_application_changes_the_reaction() {
        let (mut host, core) = open(true).await;
        let actions = core.host_context().get::<AtomicUsize>().unwrap();
        assert!(host.focus_named("react"));
        assert_eq!(actions.load(Ordering::Relaxed), 0);
        for step in [0, 1] {
            if step == 1 {
                host.press_key("space");
                host.redraw();
            }
            assert_eq!(actions.load(Ordering::Relaxed), step);
            assert_eq!(host.selected_flag("react"), Some(false));
            assert_eq!(host.named_text("react").as_deref(), Some("👍 3"));
        }
        assert!(host.enter_named("accept"));
        host.redraw();
        assert_eq!(host.selected_flag("react"), Some(true));
        assert_eq!(host.named_text("react").as_deref(), Some("👍 4"));
        assert_eq!(actions.load(Ordering::Relaxed), 1);
    }

    #[valtron_test]
    async fn restoring_direction_restores_the_same_reaction() {
        let (mut host, core) = open(false).await;
        for width in [380., 850.] {
            host.resize(size(px(width), px(420.)));
            for command in ["initial", "reverse", "restore"] {
                if command != "initial" {
                    assert!(host.enter_named(command));
                    host.redraw();
                }
                let reaction = host.named_bounds("react").unwrap();
                let reply = host.named_bounds("reply").unwrap();
                assert!(reaction.size.width < reply.size.width);
                if command == "reverse" {
                    assert_eq!(reaction.left(), reply.left());
                } else {
                    assert_eq!(reaction.right(), reply.right());
                }
                assert_eq!(host.selected_flag("react"), Some(false));
                assert_eq!(host.named_text("react").as_deref(), Some("👍 3"));
            }
        }
        assert_eq!(
            core.host_context()
                .get::<AtomicUsize>()
                .unwrap()
                .load(Ordering::Relaxed),
            0
        );
    }
}

#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn tab_reveals_controls_inside_a_single_long_scroll_row() {
    use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
    let start = Button::new("start", "Start", FEEDBACK).render(true);
    let end = Button::new("end", "End", FEEDBACK).render(true);
    let (core, view, _) = mount(html! {
        <Scroll id="viewport" class="reveal-tab-focus" height="150">
            <Stack>{start}<Stack height="720"/>{end}</Stack>
        </Scroll>
    })
    .await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(360.), px(150.)));
    assert!(host.focus_named("start"));
    let viewport = host.named_bounds("viewport").unwrap();
    assert!(host.named_bounds("end").unwrap().top() > viewport.bottom());
    for (key, id) in [("tab", "end"), ("shift-tab", "start")] {
        host.press_key(key);
        host.redraw();
        assert_eq!(host.focused_name().as_deref(), Some(id));
        let control = host.named_bounds(id).unwrap();
        assert!(
            control.top() >= viewport.top() && control.bottom() <= viewport.bottom(),
            "{control:?} in {viewport:?}"
        );
    }
}

#[cfg(feature = "desktop-headless-tests")]
#[valtron_test]
async fn primary_press_dispatches_once_even_after_release() {
    use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
    let trigger = Button::new("open", "Open", FEEDBACK)
        .with_utility_classes("activate-on-press")
        .render(true);
    let (core, view, _) =
        mount(html! {<Stack>{trigger}<Text id="fixture-feedback">Ready</Text></Stack>}).await;
    let mut host =
        HeadlessDesktop::open_with_core(view, Some(core.clone()), size(px(400.), px(400.)));
    let point = host.named_bounds("open").unwrap().center();
    host.pointer_press(point);
    assert_eq!(activation_count(&core), 1);
    host.pointer_release(point);
    assert_eq!(activation_count(&core), 1);
}
