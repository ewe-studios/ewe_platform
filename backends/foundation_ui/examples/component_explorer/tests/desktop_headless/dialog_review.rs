//! Check the nine Dialog examples on the desktop host.

use foundation_core::valtron::valtron_test;
use foundation_ui::components::{messages::SELECTABLE_DOCUMENT_CLASS, Dialog};
use foundation_ui_native::{
    desktop::{px, DesktopView, HeadlessDesktop},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action,
    action::{ActionRegistry, ActionResult, Context, Interaction},
    view::{full_view, ViewIds},
};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

use super::{explorer, type_into};

fn activate(app: &mut HeadlessDesktop, name: &str) {
    assert!(app.enter_named(name), "Activate {name}");
    app.redraw();
    assert_eq!(app.surface_error(), None);
}

fn click(app: &mut HeadlessDesktop, name: &str) {
    let center = app
        .named_bounds(name)
        .unwrap_or_else(|| panic!("Measure {name}"))
        .center();
    app.pointer_press(center);
    app.pointer_release(center);
    app.redraw();
    assert_eq!(app.surface_error(), None);
}

fn open(app: &mut HeadlessDesktop, name: &str, label: &str) {
    activate(app, name);
    assert!(app.named_bounds("dialog-content").is_some());
    let tree = app.current_accessibility_tree().unwrap();
    assert!(tree.contains(label), "Read {label} after {name}");
}

fn closed(app: &mut HeadlessDesktop, opener: &str, result: &str) {
    app.redraw();
    assert!(app.named_bounds("dialog-content").is_none());
    assert_eq!(app.focused_name().as_deref(), Some(opener));
    assert_eq!(app.named_text("dialog-result").as_deref(), Some(result));
}

#[valtron_test]
async fn cancel_restores_each_opener_and_keeps_the_unsent_draft() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        activate(&mut app, "Dialog");
        type_into(&mut app, "dialog-draft", "keep");
        assert!(app.focus_named("dialog-draft"));
        app.press_key("x");
        let draft = app.draft_value("dialog-draft").unwrap();
        assert!(draft.contains('x'));
        click(&mut app, "dialog-open");
        assert!(app
            .current_accessibility_tree()
            .unwrap()
            .contains("Date of Birth"));
        type_into(&mut app, "dialog-form-input", "reply");
        type_into(&mut app, "dialog-birth", "20000101");
        activate(&mut app, "dialog-other-open");
        assert!(app
            .current_accessibility_tree()
            .unwrap()
            .contains("Other Dialog"));
        app.press_key("escape");
        assert_eq!(app.focused_name().as_deref(), Some("dialog-other-open"));
        assert_eq!(
            app.draft_value("dialog-form-input").as_deref(),
            Some("reply")
        );
        assert_eq!(app.draft_value("dialog-birth").as_deref(), Some("20000101"));
        click(&mut app, "dialog-close");
        closed(&mut app, "dialog-open", "Cancelled");
        assert_eq!(app.draft_value("dialog-draft"), Some(draft));
        assert_eq!(
            app.named_text("dialog-draft-status").as_deref(),
            Some("Draft: keep")
        );
        open(&mut app, "dialog-open", "Example dialog");
        activate(&mut app, "dialog-confirm");
        closed(&mut app, "dialog-open", "Confirmed");
    }
}

#[valtron_test]
async fn untitled_and_restart_dialogs_report_one_choice() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        activate(&mut app, "Dialog");
        open(&mut app, "dialog-untitled", "Dialog without Title");
        assert!(app.named_bounds("dialog-title").is_none());
        app.press_key("escape");
        closed(&mut app, "dialog-untitled", "Cancelled");
        open(&mut app, "dialog-custom", "Restart Now");
        assert_eq!(app.named_text("dialog-close").as_deref(), Some("Later"));
        app.press_key("escape");
        assert!(app.named_bounds("dialog-content").is_some());
        assert_eq!(
            app.named_text("dialog-count").as_deref(),
            Some("Decisions: 1")
        );
        click(&mut app, "dialog-close");
        closed(&mut app, "dialog-custom", "Restart postponed");
        open(&mut app, "dialog-custom", "Restart Now");
        activate(&mut app, "dialog-confirm");
        closed(&mut app, "dialog-custom", "Restart requested");
        assert_eq!(
            app.named_text("dialog-count").as_deref(),
            Some("Decisions: 3")
        );
        activate(&mut app, "dialog-reset");
        assert_eq!(
            app.named_text("dialog-count").as_deref(),
            Some("Decisions: 0")
        );
    }
}

#[valtron_test]
async fn wheel_reaches_last_row_without_moving_footer_or_focus() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        activate(&mut app, "Dialog");
        for screen in [1320., 640.] {
            app.resize(gpui::size(px(screen), px(720.)));
            open(&mut app, "dialog-scroll", "Dialog with scrollbar");
            let viewport = app.named_bounds("dialog-rows").unwrap();
            let first = app.named_bounds("dialog-row-1").unwrap();
            assert!(first.top() >= viewport.top() && first.bottom() <= viewport.bottom());
            assert!(app
                .named_bounds("dialog-row-14")
                .is_none_or(|row| row.bottom() > viewport.bottom()));
            let footer = app.named_bounds("dialog-confirm").unwrap();
            let focus = app.focused_name();
            assert_eq!(focus.as_deref(), Some("dialog-rows"));
            app.scroll_event(ScrollEvent {
                position: viewport.center(),
                delta: ScrollDelta::Pixels(point(px(0.), px(-480.))),
                modifiers: Modifiers::default(),
                touch_phase: TouchPhase::Moved,
                source: ScrollSource::Pointer,
            });
            app.redraw();
            let last = app.named_bounds("dialog-row-14").unwrap();
            assert!(last.top() >= viewport.top() && last.bottom() <= viewport.bottom());
            assert_eq!(app.focused_name(), focus);
            assert_eq!(app.named_bounds("dialog-confirm"), Some(footer));
            app.press_key("home");
            assert_eq!(app.named_bounds("dialog-row-1"), Some(first));
            app.press_key("end");
            assert_eq!(app.named_bounds("dialog-row-14"), Some(last));
            app.press_key("tab");
            assert_eq!(app.focused_name().as_deref(), Some("dialog-close"));
            assert_eq!(app.named_bounds("dialog-row-14"), Some(last));
            click(&mut app, "dialog-confirm");
            closed(&mut app, "dialog-scroll", "Confirmed");
        }
    }
}

#[valtron_test]
async fn table_selection_and_selectable_text_stay_in_the_current_dialog() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        activate(&mut app, "Dialog");
        open(&mut app, "dialog-table", "Dialog with Table");
        assert_eq!(app.selected_flag("dialog-notes"), Some(false));
        click(&mut app, "dialog-notes");
        assert_eq!(app.selected_flag("dialog-notes"), Some(true));
        activate(&mut app, "dialog-brief");
        assert_eq!(app.selected_flag("dialog-brief"), Some(true));
        assert_eq!(app.selected_flag("dialog-notes"), Some(false));
        app.press_key("escape");
        closed(&mut app, "dialog-table", "Cancelled");
        open(&mut app, "dialog-text", "Select this message.");
        assert_eq!(app.focused_name().as_deref(), Some("dialog-message"));
        app.press_key("tab");
        assert_eq!(app.focused_name().as_deref(), Some("dialog-close"));
        app.press_key("shift-tab");
        assert_eq!(app.focused_name().as_deref(), Some("dialog-message"));
        click(&mut app, "dialog-message");
        assert_eq!(app.focused_name().as_deref(), Some("dialog-message"));
        app.press_key(if cfg!(target_os = "macos") {
            "cmd-a"
        } else {
            "ctrl-a"
        });
        app.press_key(if cfg!(target_os = "macos") {
            "cmd-c"
        } else {
            "ctrl-c"
        });
        assert_eq!(
            app.clipboard_text().as_deref(),
            Some("Select this message.")
        );
        activate(&mut app, "dialog-confirm");
        closed(&mut app, "dialog-text", "Confirmed");
    }
}

#[valtron_test]
async fn padded_rounded_and_compact_dialogs_keep_actions_in_reach() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        activate(&mut app, "Dialog");
        for screen in [1320., 640.] {
            app.resize(gpui::size(px(screen), px(720.)));
            for (name, inset) in [
                ("dialog-padding", 40.),
                ("dialog-style", 24.),
                ("dialog-width", 16.),
            ] {
                open(
                    &mut app,
                    name,
                    if name == "dialog-width" {
                        "Done"
                    } else {
                        "Custom Dialog Title"
                    },
                );
                let body = app.named_bounds("dialog-content").unwrap();
                let width = if name == "dialog-width" { 400. } else { 480. };
                let left = (screen - width) / 2.;
                let expected =
                    gpui::Bounds::new(point(px(left), px(0.)), gpui::size(px(width), px(0.)))
                        .scale(app.scale_factor());
                assert!(
                    app.painted_quads()
                        .iter()
                        .any(|quad| quad.bounds.size.width == expected.size.width
                            && quad.bounds.left() == expected.left()),
                    "Paint the centered {name} surface"
                );
                assert!(
                    (body.left() - px(left + inset)).abs() <= px(1.),
                    "{name} inset at {screen}: {body:?}"
                );
                let cancel = app.named_bounds("dialog-close").unwrap();
                assert!(
                    cancel.left() >= body.left()
                        && cancel.bottom() <= body.bottom()
                        && cancel.bottom() <= px(720.)
                );
                if name == "dialog-width" {
                    click(&mut app, "dialog-confirm");
                    closed(&mut app, name, "Done");
                } else {
                    activate(&mut app, "dialog-close");
                    closed(&mut app, name, "Cancelled");
                }
            }
        }
    }
}

#[action(host)]
async fn dialog_focus_fixture(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    let content = foundation_ui_runtime::html! {
        <Stack class={SELECTABLE_DOCUMENT_CLASS}>
            <Stack hidden="true"><Text id="hidden-message">Hidden</Text></Stack>
            <Text id="unavailable-message" enabled="false">Unavailable</Text>
            <Text id="first-message">First</Text>
            <Text id="last-message">Last</Text>
        </Stack>
    };
    let modal = Dialog::new("messages", "Messages").render(content);
    let root = foundation_ui_runtime::html! { <Stack>{modal}</Stack> };
    full_view(ctx, ctx.receiver(), &root, None::<&()>)
}

#[valtron_test]
async fn modal_traversal_skips_hidden_and_disabled_messages() {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    let mut actions = ActionRegistry::new();
    actions.register(dialog_focus_fixture).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, "host:dialog_focus_fixture".to_owned())
        .await
        .unwrap();
    let mut app = HeadlessDesktop::open_with_core(view, Some(core), gpui::size(px(640.), px(480.)));
    assert_eq!(app.focused_name().as_deref(), Some("first-message"));
    for (key, expected) in [
        ("shift-tab", "last-message"),
        ("tab", "first-message"),
        ("tab", "last-message"),
    ] {
        app.press_key(key);
        assert_eq!(app.focused_name().as_deref(), Some(expected));
    }
}
