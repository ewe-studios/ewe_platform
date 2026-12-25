//! Check the desktop Sheet, `AlertDialog`, and Notification catalog actions.

use std::sync::Mutex;

use accesskit::{Live, Node, Role};
use foundation_core::valtron::valtron_test;
use foundation_ui::components::{
    overlays::{AlertDialog, CloseReason, Notification, Sheet, SheetEdge},
    Button, Dialog, TextInput,
};
use foundation_ui_native::{
    desktop::{point, px, size, DesktopView, HeadlessDesktop},
    EventInput, NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action,
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{full_view_with_mount, template_types::Html, MountedView, ViewIds},
};
use foundation_ui_wire::{OwnedFrame, WireLimits};

use super::dialog::find;

const PANEL: &str = "host:desktop_catalog_panel";

struct PanelDocument {
    direction: &'static str,
    sheet: Sheet,
    alert: AlertDialog,
    events: Vec<String>,
    mount: Option<MountedView>,
}

fn render_panel(state: &PanelDocument) -> Html {
    let sheet_open = Button::new("sheet-open", "Open sheet", PANEL)
        .with_value("open-sheet")
        .render(true);
    let alert_open = Button::new("alert-open", "Open alert", PANEL)
        .with_value("open-alert")
        .render(true);
    let draft = TextInput::new("panel-draft", "Draft").render("Keep this draft");
    let sheet = state.sheet.render(html! {
        <Stack id="sheet-body" width="160" height="110">
            <Text>Sheet details</Text>
            <CancelButton id="sheet-cancel" value="cancel-sheet" on:tap={desktop_catalog_panel}>
                Close sheet
            </CancelButton>
        </Stack>
    });
    let confirm = Button::new("alert-confirm", "Confirm deletion", PANEL)
        .with_value("confirm-alert")
        .render(true);
    let alert = state.alert.render(html! {
        <Stack id="alert-body" width="180" height="110">
            <Text>Delete the saved draft?</Text>
            {confirm}
            <CancelButton id="alert-cancel" value="cancel-alert" on:tap={desktop_catalog_panel}>
                Keep draft
            </CancelButton>
        </Stack>
    });
    let mut root = html! {
        <Stack id="interrupt-fixture">{draft}{sheet_open}{alert_open}{sheet}{alert}</Stack>
    };
    root.attributes.push(("dir".into(), state.direction.into()));
    root
}

#[action(host)]
async fn desktop_panel_index(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    let state = ctx.get::<Mutex<PanelDocument>>().expect("Panel fixture");
    let mut state = state.lock().unwrap();
    let pane = render_panel(&state);
    state.mount = full_view_with_mount(ctx, ctx.receiver(), &pane, None::<&()>)?;
    Ok(())
}

#[action(host)]
async fn desktop_catalog_panel(ctx: &Context, event: Interaction<()>) -> ActionResult {
    let state = ctx.get::<Mutex<PanelDocument>>().expect("Panel fixture");
    let mut state = state.lock().unwrap();
    let source = match event.input_value.as_str() {
        "open-sheet" => {
            assert!(state.sheet.open());
            "sheet-open"
        }
        "cancel-sheet" => {
            assert!(state.sheet.dismiss());
            "sheet-cancel"
        }
        "open-alert" => {
            state.alert.open();
            "alert-open"
        }
        "confirm-alert" => {
            assert!(!state.alert.close(CloseReason::Confirm, |_| false));
            "alert-confirm"
        }
        "cancel-alert" => {
            assert!(state.alert.close(CloseReason::Cancel, |_| true));
            "alert-cancel"
        }
        value => panic!("Unexpected panel action {value}"),
    };
    state.events.push(event.input_value.clone());
    let pane = render_panel(&state);
    let mount = state.mount.as_mut().expect("Mounted panel");
    assert!(mount.owns_event(source, &event));
    if source == "alert-confirm" {
        return Ok(());
    }
    mount.replace_named(ctx, ctx.receiver(), "interrupt-fixture", &pane, None::<&()>)
}

async fn mount_panel(direction: &'static str) -> (std::sync::Arc<NativeCore>, DesktopView) {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(PanelDocument {
        direction,
        sheet: Sheet::new("sheet", "Sheet details", SheetEdge::End).with_overlay_closable(false),
        alert: AlertDialog::new("alert", "Delete draft?"),
        events: Vec::new(),
        mount: None,
    }));
    let mut actions = ActionRegistry::new();
    actions.register(desktop_panel_index).unwrap();
    actions.register(desktop_catalog_panel).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, "host:desktop_panel_index".into())
        .await
        .unwrap();
    (core, view)
}

// WHY: A logical sheet edge always follows the reading direction.
// WHAT: Measure the end sheet in both directions, then dismiss it and verify focus.
#[valtron_test]
async fn interrupt_catalog_sheet_uses_the_logical_edge_and_restores_the_opener() {
    for (direction, expect_right) in [("ltr", true), ("rtl", false)] {
        let (core, view) = mount_panel(direction).await;
        let state = core.host_context().get::<Mutex<PanelDocument>>().unwrap();
        let mut desktop =
            HeadlessDesktop::open_with_core(view, Some(core), size(px(420.), px(280.)));
        assert!(desktop.focus_named("sheet-open"));
        desktop.press_key("enter");
        let body = desktop.named_bounds("sheet-body").expect("Open sheet body");
        assert_eq!(body.center().x > px(210.), expect_right);
        let opposite = point(px(if expect_right { 8. } else { 412. }), px(260.));
        desktop.pointer_press(opposite);
        desktop.pointer_release(opposite);
        assert!(desktop.named_bounds("sheet-body").is_some());
        assert!(desktop.focus_named("sheet-cancel"));
        desktop.press_key("escape");
        assert!(desktop.named_bounds("sheet-body").is_none());
        assert_eq!(desktop.focused_name().as_deref(), Some("sheet-open"));
        assert_eq!(state.lock().unwrap().events, ["open-sheet", "cancel-sheet"]);
    }
}

// WHY: A declined destructive action must keep the draft and current focus.
// WHAT: Press the backdrop, try the vetoed action, and then accept one cancellation.
#[valtron_test]
async fn interrupt_catalog_alert_veto_keeps_draft_and_focus_until_cancel() {
    let (core, view) = mount_panel("ltr").await;
    let state = core.host_context().get::<Mutex<PanelDocument>>().unwrap();
    let mut desktop = HeadlessDesktop::open_with_core(view, Some(core), size(px(420.), px(280.)));
    assert!(desktop.focus_named("alert-open"));
    desktop.press_key("enter");
    assert!(desktop.named_bounds("alert-body").is_some());
    let outside = point(px(4.), px(275.));
    desktop.pointer_press(outside);
    desktop.pointer_release(outside);
    assert!(desktop.named_bounds("alert-body").is_some());
    assert!(desktop.focus_named("alert-confirm"));
    desktop.press_key("enter");
    assert!(desktop.named_bounds("alert-body").is_some());
    assert_eq!(desktop.focused_name().as_deref(), Some("alert-confirm"));
    assert_eq!(
        desktop.named_value("panel-draft").as_deref(),
        Some("Keep this draft")
    );
    desktop.press_key("escape");
    assert!(desktop.named_bounds("alert-body").is_none());
    assert_eq!(desktop.focused_name().as_deref(), Some("alert-open"));
    assert_eq!(
        state.lock().unwrap().events,
        ["open-alert", "confirm-alert", "cancel-alert"]
    );
}

struct NotificationDocument {
    notifications: Notification,
    mount: Option<MountedView>,
    shown: Vec<String>,
}

#[action(host)]
async fn desktop_notification_index(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    let state = ctx
        .get::<Mutex<NotificationDocument>>()
        .expect("Notification fixture");
    let mut state = state.lock().unwrap();
    let notices = state.notifications.render();
    let draft = TextInput::new("notification-draft", "Draft").render("Pending upload");
    let panel = Dialog::new("upload-dialog", "Upload").render(draft);
    let root = html! { <Stack>{notices}{panel}</Stack> };
    state.mount = full_view_with_mount(ctx, ctx.receiver(), &root, None::<&()>)?;
    Ok(())
}

#[action(host)]
async fn desktop_notify_task(ctx: &Context, event: Interaction<()>) -> ActionResult {
    let state = ctx
        .get::<Mutex<NotificationDocument>>()
        .expect("Notification fixture");
    let mut state = state.lock().unwrap();
    let key = event.input_value;
    if !state
        .notifications
        .push(key.clone(), format!("Canceled {key}"))
    {
        return Ok(());
    }
    state.shown.push(key);
    let notices = state.notifications.render();
    state.mount.as_mut().unwrap().replace_named(
        ctx,
        ctx.receiver(),
        "notifications",
        &notices,
        None::<&()>,
    )
}

// WHY: Duplicate task events must add one notification and leave the dialog focus intact.
// WHAT: Deliver two keys and a duplicate through application frames and inspect the result.
#[valtron_test]
async fn interrupt_catalog_notifications_keep_one_live_entry_per_key_and_retain_focus() {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(NotificationDocument {
        notifications: Notification::new("notifications"),
        mount: None,
        shown: Vec::new(),
    }));
    let mut actions = ActionRegistry::new();
    actions.register(desktop_notification_index).unwrap();
    actions.register(desktop_notify_task).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, "host:desktop_notification_index".into())
        .await
        .unwrap();
    let state = core
        .host_context()
        .get::<Mutex<NotificationDocument>>()
        .unwrap();
    let limits = WireLimits::default();
    let mut frames = Vec::new();
    for key in ["task-a", "task-a", "task-b"] {
        let mut event = EventInput::receiving_view();
        event.value = key.to_owned();
        if let Some(bytes) = core
            .trigger("host:desktop_notify_task".into(), event)
            .await
            .unwrap()
        {
            frames.push(OwnedFrame::new(bytes, &limits).unwrap());
        }
    }
    let mut shape = view.clone();
    let mut desktop = HeadlessDesktop::open(view, size(px(420.), px(280.)));
    assert!(desktop.focus_named("notification-draft"));
    for frame in &frames {
        shape.apply_frame(frame, &limits).unwrap();
        desktop.apply_frame(frame, &limits).unwrap();
        assert_eq!(
            desktop.focused_name().as_deref(),
            Some("notification-draft")
        );
    }
    assert_eq!(state.lock().unwrap().shown, ["task-a", "task-b"]);
    let notices = find(shape.root(), "notifications").expect("Names of live notifications");
    assert_eq!(notices.children().len(), 2);
    for key in ["task-a", "task-b"] {
        let mut semantic = Node::new(Role::Unknown);
        assert!(find(shape.root(), key)
            .unwrap()
            .apply_live_region_accessibility(&mut semantic));
        assert_eq!(semantic.live(), Some(Live::Polite));
    }
}
