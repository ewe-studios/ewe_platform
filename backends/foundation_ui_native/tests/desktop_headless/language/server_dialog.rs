//! Exercise remote desktop dialog and field actions through native input.

use std::sync::{Arc, Mutex};

use foundation_context::Ctx;
use foundation_core::valtron::valtron_test;
use foundation_ui::components::{overlays::Popover, Button, Dialog, TextInput};
use foundation_ui_native::{
    desktop::{px, size, DesktopView, HeadlessDesktop},
    CoreError, HostTransport, NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action,
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin},
    dispatch::{Connection, Dispatcher, DispatcherBuilder},
    html,
    view::{full_view_with_mount, template_types::Html, MountedView, ViewIds},
};
use foundation_ui_wire::{writer::ClientCaps, MountSurface, Platform};

const DRAFT: &str = "server-draft";
const SLOT: &str = "server-confirm-slot";
const OPENER: &str = "server-open";
const CANCEL: &str = "server-cancel";
const COLLECTION: &str = "server-collection";
const FORMAT: &str = "server-format";

#[derive(Default)]
struct Document {
    draft: String,
    mount: Option<MountedView>,
    calls: Vec<&'static str>,
}

fn draft(value: &str) -> Html {
    TextInput::new(DRAFT, "Draft")
        .with_submit("server:desktop_save_draft")
        .render(value.to_owned())
}

fn slot(open: bool) -> Html {
    let mut slot = html! { <Stack id="server-confirm-slot" /> };
    if open {
        let cancel = html! {
            <CancelButton id="server-cancel" on:tap={desktop_cancel_dialog}>Keep draft</CancelButton>
        };
        slot.children
            .push(Dialog::new("server-confirm", "Publish draft?").render(cancel));
    }
    slot
}

fn collection(second: bool) -> Html {
    let name = if second {
        "server-row-two"
    } else {
        "server-row-one"
    };
    let selected = Button::new(name, "Item", "server:desktop_replace_row").render(true);
    html! { <Stack id="server-collection">{selected}</Stack> }
}

fn format_slot(open: bool) -> Html {
    let mut slot = html! { <Stack id="server-format-slot" /> };
    if open {
        let mut popup =
            Popover::new("server-format-popup", "Formatting options").with_anchor(FORMAT);
        popup.open();
        slot.children.push(
            popup
                .render(html! {
                    <Stack height="64"><Text>Format text</Text></Stack>
                })
                .unwrap(),
        );
    }
    slot
}

#[action(server)]
async fn desktop_server_index(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    let state = ctx.get::<Mutex<Document>>().expect("Server document");
    let mut state = state.lock().unwrap();
    let draft = draft(&state.draft);
    let open = Button::new(OPENER, "Publish", "server:desktop_open_dialog").render(true);
    let format = Button::new(FORMAT, "Format", "server:desktop_open_format").render(true);
    let root = html! { <Stack>
        {draft}{open}{slot(false)}{collection(false)}
        <Stack height="180" />{format}{format_slot(false)}
    </Stack> };
    state.mount = full_view_with_mount(ctx, ctx.receiver(), &root, None::<&()>)?;
    Ok(())
}

#[action(server)]
async fn desktop_save_draft(ctx: &Context, event: Interaction<()>) -> ActionResult {
    let state = ctx.get::<Mutex<Document>>().expect("Server document");
    let mut state = state.lock().unwrap();
    let mount = state.mount.as_ref().unwrap();
    assert!(mount.owns_event(DRAFT, &event));
    mount.refresh(ctx, ctx.receiver(), &draft(&event.input_value), &[DRAFT])?;
    state.draft = event.input_value;
    state.calls.push("save");
    Ok(())
}

fn set_dialog(ctx: &Context, event: &Interaction<()>, control: &str, open: bool) -> ActionResult {
    let state = ctx.get::<Mutex<Document>>().expect("Server document");
    let mut state = state.lock().unwrap();
    let mount = state.mount.as_mut().unwrap();
    assert!(mount.owns_event(control, event));
    mount.replace_named(ctx, ctx.receiver(), SLOT, &slot(open), None::<&()>)?;
    state.calls.push(if open { "open" } else { "cancel" });
    Ok(())
}

#[action(server)]
async fn desktop_open_dialog(ctx: &Context, event: Interaction<()>) -> ActionResult {
    set_dialog(ctx, &event, OPENER, true)
}

#[action(server)]
async fn desktop_cancel_dialog(ctx: &Context, event: Interaction<()>) -> ActionResult {
    set_dialog(ctx, &event, CANCEL, false)
}

#[action(server)]
async fn desktop_replace_row(ctx: &Context, event: Interaction<()>) -> ActionResult {
    let state = ctx.get::<Mutex<Document>>().expect("Server document");
    let mut state = state.lock().unwrap();
    let mount = state.mount.as_mut().unwrap();
    assert!(mount.owns_event("server-row-one", &event));
    mount.replace_named(
        ctx,
        ctx.receiver(),
        COLLECTION,
        &collection(true),
        None::<&()>,
    )?;
    state.calls.push("replace row");
    Ok(())
}

#[action(server)]
async fn desktop_open_format(ctx: &Context, event: Interaction<()>) -> ActionResult {
    let state = ctx.get::<Mutex<Document>>().expect("Server document");
    let mut state = state.lock().unwrap();
    let mount = state.mount.as_mut().unwrap();
    assert!(mount.owns_event(FORMAT, &event));
    mount.replace_named(
        ctx,
        ctx.receiver(),
        "server-format-slot",
        &format_slot(true),
        None::<&()>,
    )?;
    state.calls.push("format");
    Ok(())
}

struct Transport {
    ctx: Ctx,
    dispatcher: Dispatcher,
    connection: Connection,
}

#[async_trait::async_trait]
impl HostTransport for Transport {
    async fn send(&self, request: Vec<u8>) -> Result<Option<Vec<u8>>, CoreError> {
        Ok(Some(
            self.dispatcher
                .dispatch(&self.ctx, &self.connection, &request)
                .await,
        ))
    }
}

// WHY: Cancel must preserve a draft that the remote application accepted.
// WHAT: Type, submit, open and cancel through a simulated native desktop.
#[valtron_test]
async fn remote_dialog_keeps_submitted_draft_and_restores_keyboard_focus() {
    let ctx = Ctx::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(Document::default()));
    let state = ctx.get::<Mutex<Document>>().unwrap();
    let mut registry = ActionRegistry::new();
    registry.register(desktop_server_index).unwrap();
    registry.register(desktop_save_draft).unwrap();
    registry.register(desktop_open_dialog).unwrap();
    registry.register(desktop_cancel_dialog).unwrap();
    registry.register(desktop_replace_row).unwrap();
    registry.register(desktop_open_format).unwrap();
    let transport = Arc::new(Transport {
        ctx,
        dispatcher: DispatcherBuilder::new(Origin::Server, Arc::new(registry)).build(),
        connection: Connection::stateless(
            ClientCaps::native_current(Platform::Desktop),
            MountSurface::Native,
            1,
        ),
    });
    let core = NativeCore::remote(
        NativePlatform::Desktop,
        [
            "desktop_server_index",
            "desktop_save_draft",
            "desktop_open_dialog",
            "desktop_cancel_dialog",
            "desktop_replace_row",
            "desktop_open_format",
        ]
        .map(str::to_owned)
        .into(),
        transport,
    )
    .unwrap();
    let view = DesktopView::from_action(&core, "server:desktop_server_index".into())
        .await
        .unwrap();
    let mut desktop = HeadlessDesktop::open_with_core(view, Some(core), size(px(480.), px(320.)));
    assert!(desktop.focus_named(DRAFT));
    for key in ["p", "l", "a", "n", "enter"] {
        desktop.press_key(key);
    }
    assert_eq!(desktop.named_value(DRAFT).as_deref(), Some("plan"));
    desktop.press_key("tab");
    assert_eq!(desktop.focused_name().as_deref(), Some(OPENER));
    desktop.press_key("enter");
    assert_eq!(desktop.focused_name().as_deref(), Some(CANCEL));
    desktop.press_key("enter");
    assert_eq!(desktop.focused_name().as_deref(), Some(OPENER));
    assert!(desktop.named_bounds(CANCEL).is_none());
    assert_eq!(desktop.named_value(DRAFT).as_deref(), Some("plan"));
    assert!(desktop.focus_named("server-row-one"));
    desktop.press_key("enter");
    assert!(desktop.named_bounds("server-row-one").is_none());
    assert!(desktop.named_bounds("server-row-two").is_some());
    assert!(desktop.focus_named(FORMAT));
    desktop.press_key("enter");
    let trigger = desktop.named_bounds(FORMAT).expect("Format trigger");
    let popup = desktop
        .named_bounds("server-format-popup")
        .expect("Format popup");
    assert!(popup.bottom() <= trigger.top());
    assert!(popup.top() >= px(0.));
    assert!(popup.right() <= px(480.));
    let state = state.lock().unwrap();
    assert_eq!(
        state.calls,
        ["save", "open", "cancel", "replace row", "format"]
    );
    assert_eq!(state.draft, "plan");
}
