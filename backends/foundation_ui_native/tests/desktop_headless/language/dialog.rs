//! Check the public Dialog through named desktop actions without a window.

use std::sync::Mutex;

use foundation_core::valtron::valtron_test;
use foundation_ui::components::{Button, Dialog, TextInput};
use foundation_ui_native::{
    desktop::{DesktopModalFocus, DesktopNode, DesktopView},
    EventInput, NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{full_view_with_mount, template_types::Html, MountedView, RenderPlatform, ViewIds},
};
use foundation_ui_wire::{NodeKind, OwnedFrame, WireLimits};

const DRAFT: &str = "Quarterly budget";
const SLOT: &str = "dialog-slot";
const DRAFT_NAME: &str = "draft";

#[derive(Default)]
struct Fixture {
    mount: Mutex<Option<MountedView>>,
}

fn draft(value: &str) -> Html {
    TextInput::new(DRAFT_NAME, "Draft")
        .with_submit("host:dialog_fixture_draft")
        .render(value.to_owned())
}

fn slot(open: bool) -> Html {
    let mut slot = html! { <Stack id="dialog-slot" /> };
    if open {
        let cancel = html! {
            <CancelButton id="dialog-cancel" value="keep-draft" on:tap={CloseDialog}>
                Keep draft
            </CancelButton>
        };
        slot.children
            .push(Dialog::new("confirm-publish", "Publish draft?").render(cancel));
    }
    slot
}

struct DialogIndex;

#[foundation_ui_runtime::view_defaults(name = "dialog_fixture_index")]
impl RenderPlatform for DialogIndex {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The test action applies its frame without asynchronous I/O"
    )]
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        let draft = draft("");
        let opener = Button::new("dialog-open", "Publish", "host:dialog_fixture_open").render(true);
        let mut root = html! { <Stack /> };
        root.children.extend([draft, opener, slot(false)]);
        let mount = full_view_with_mount(ctx, ctx.receiver(), &root, None::<&()>)?;
        *ctx.get::<Fixture>()
            .expect("Dialog fixture")
            .mount
            .lock()
            .expect("Mount lock") = mount;
        Ok(())
    }
}

fn set_dialog(ctx: &Context, control: &str, event: &Interaction<()>, open: bool) -> ActionResult {
    let fixture = ctx.get::<Fixture>().expect("Dialog fixture");
    let mut mount = fixture.mount.lock().expect("Mount lock");
    let mount = mount.as_mut().expect("Mounted dialog fixture");
    assert!(
        mount.owns_event(control, event),
        "Use the current named dialog control"
    );
    mount.replace_named(ctx, ctx.receiver(), SLOT, &slot(open), None::<&()>)
}

struct EnterDraft;

#[foundation_ui_runtime::view_defaults(name = "dialog_fixture_draft")]
impl RenderPlatform for EnterDraft {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The test action applies its frame without asynchronous I/O"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let fixture = ctx.get::<Fixture>().expect("Dialog fixture");
        let mount = fixture.mount.lock().expect("Mount lock");
        let mount = mount.as_ref().expect("Mounted draft fixture");
        assert!(
            mount.owns_event(DRAFT_NAME, &event),
            "Use the current draft field"
        );
        mount.refresh(
            ctx,
            ctx.receiver(),
            &draft(&event.input_value),
            &[DRAFT_NAME],
        )
    }
}

struct OpenDialog;

#[foundation_ui_runtime::view_defaults(name = "dialog_fixture_open")]
impl RenderPlatform for OpenDialog {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The test action applies its frame without asynchronous I/O"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        set_dialog(ctx, "dialog-open", &event, true)
    }
}

struct CloseDialog;

#[foundation_ui_runtime::view_defaults(name = "dialog_fixture_close")]
impl RenderPlatform for CloseDialog {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The test action applies its frame without asynchronous I/O"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        assert_eq!(event.input_value, "keep-draft");
        set_dialog(ctx, "dialog-cancel", &event, false)
    }
}

pub(super) fn find<'a>(node: &'a DesktopNode, name: &str) -> Option<&'a DesktopNode> {
    if node.name() == Some(name) {
        return Some(node);
    }
    node.children().iter().find_map(|child| find(child, name))
}

pub(super) async fn tap(
    core: &NativeCore,
    view: &mut DesktopView,
    name: &str,
    limits: &WireLimits,
) {
    let node = find(view.root(), name).expect("Named desktop control");
    let (reference, event): (_, EventInput) = node.tap_action().expect("Action binding");
    apply_action(core, view, reference.to_owned(), event, limits).await;
}

async fn apply_action(
    core: &NativeCore,
    view: &mut DesktopView,
    reference: String,
    event: EventInput,
    limits: &WireLimits,
) {
    let bytes = core
        .trigger(reference, event)
        .await
        .expect("Run named action")
        .expect("Action updated the view");
    let frame = OwnedFrame::new(bytes, limits).expect("Verify action frame");
    view.apply_frame(&frame, limits)
        .expect("Apply desktop frame");
}

async fn fixture() -> (std::sync::Arc<NativeCore>, DesktopView, WireLimits) {
    let mut registry = ActionRegistry::new();
    registry
        .register(DialogIndex)
        .expect("Register dialog index");
    registry
        .register(OpenDialog)
        .expect("Register dialog opener");
    registry
        .register(CloseDialog)
        .expect("Register cancellation");
    registry
        .register(EnterDraft)
        .expect("Register the draft editor");
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Fixture::default());
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, registry).build();
    let limits = WireLimits::default();
    let bytes = core
        .open_index::<DialogIndex>()
        .await
        .expect("Open draft view");
    let frame = OwnedFrame::new(bytes, &limits).expect("Verify initial frame");
    let view = DesktopView::from_frame(&frame, &limits).expect("Mount initial desktop view");
    (core, view, limits)
}

// WHY: A user who cancels publishing must keep the same draft.
// WHAT: Open the public dialog by name and dismiss it with its distinct cancel action.
#[valtron_test]
async fn dialog_cancel_preserves_the_named_draft() {
    let (core, mut view, limits) = fixture().await;

    let input = find(view.root(), DRAFT_NAME).expect("Draft input");
    let draft_id = input.id();
    assert_eq!(input.value(), Some(""));
    let action = input
        .submit_action()
        .expect("Draft submit action")
        .to_owned();
    let event = EventInput {
        node_id: draft_id,
        event_name: "submit".into(),
        value: DRAFT.into(),
        checked: false,
        parent_node: input.parent(),
        state: Vec::new(),
    };
    apply_action(&core, &mut view, action, event, &limits).await;
    assert!(find(view.root(), "confirm-publish").is_none());
    tap(&core, &mut view, "dialog-open", &limits).await;
    let modal = find(view.root(), "confirm-publish").expect("Open dialog");
    assert_eq!(modal.kind(), NodeKind::MODAL);
    assert_eq!(modal.label(), Some("Publish draft?"));
    tap(&core, &mut view, "dialog-cancel", &limits).await;
    assert!(find(view.root(), "confirm-publish").is_none());
    let draft = find(view.root(), "draft").expect("Existing draft input");
    assert_eq!(draft.id(), draft_id);
    assert_eq!(draft.value(), Some(DRAFT));
}

// WHY: A cancelled modal must return keyboard focus to the command that opened it.
// WHAT: Check the policy used by the desktop renderer to enter, trap and restore focus.
#[valtron_test]
async fn dialog_traps_focus_and_restores_the_named_opener() {
    let (core, mut view, limits) = fixture().await;
    let opener = find(view.root(), "dialog-open").unwrap().id();
    let draft = find(view.root(), "draft").unwrap().id();
    let mut focus = DesktopModalFocus::default();
    assert_eq!(focus.update(&view, Some(opener)), None);

    tap(&core, &mut view, "dialog-open", &limits).await;
    let cancel = find(view.root(), "dialog-cancel").unwrap().id();
    assert_eq!(focus.update(&view, Some(opener)), Some(cancel));
    assert_eq!(focus.step(Some(cancel), false), Some(cancel));
    assert_eq!(focus.step(Some(cancel), true), Some(cancel));
    assert_eq!(focus.step(Some(draft), false), Some(cancel));

    tap(&core, &mut view, "dialog-cancel", &limits).await;
    assert_eq!(focus.update(&view, Some(cancel)), Some(opener));
    assert_eq!(focus.step(Some(opener), false), None);
}
