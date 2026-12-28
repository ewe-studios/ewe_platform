//! Check named desktop component content and actions without a window.

use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc, Mutex,
};

use foundation_core::valtron::valtron_test;
use foundation_ui::components::{
    collections::{Empty, Pagination},
    messages::{Attachment, Clipboard},
};
use foundation_ui_native::{desktop::DesktopView, NativeCore, NativePlatform};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{
        full_view_with_mount, index_content, template_types::Html, MountedView, RenderPlatform,
        ViewIds,
    },
};
use foundation_ui_wire::{OwnedFrame, WireLimits};

use super::dialog::{find, tap};

struct Fixture {
    root: Html,
    activations: AtomicUsize,
    mount: Mutex<Option<MountedView>>,
    clipboard: Mutex<Vec<String>>,
}

struct ContentIndex;

#[foundation_ui_runtime::view_defaults(name = "desktop_content_fixture")]
impl RenderPlatform for ContentIndex {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The test action applies its frame without asynchronous I/O"
    )]
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        let fixture = ctx.get::<Fixture>().expect("Content fixture");
        let mount = full_view_with_mount(ctx, ctx.receiver(), &fixture.root, None::<&()>)?;
        *fixture.mount.lock().expect("Content mount lock") = mount;
        Ok(())
    }
}

struct ResetSearch;

#[foundation_ui_runtime::view_defaults(name = "desktop_content_reset")]
impl RenderPlatform for ResetSearch {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        ctx.get::<Fixture>()
            .expect("Content fixture")
            .activations
            .fetch_add(1, Ordering::Relaxed);
        index_content(ctx, html! { <Text id="reset-result">All projects</Text> }).await
    }
}

pub(super) const FEEDBACK: &str = "host:desktop_content_feedback";
pub(super) const COPY: &str = "host:desktop_content_copy";

struct Feedback;

#[foundation_ui_runtime::view_defaults(name = "desktop_content_feedback")]
impl RenderPlatform for Feedback {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The test action applies its frame without asynchronous I/O"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        assert_eq!(event.event_name, "tap");
        let fixture = ctx.get::<Fixture>().expect("Content fixture");
        fixture.activations.fetch_add(1, Ordering::Relaxed);
        refresh_feedback(ctx, &fixture, "Action accepted")
    }
}

struct CopyDraft;

#[foundation_ui_runtime::view_defaults(name = "desktop_content_copy")]
impl RenderPlatform for CopyDraft {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The test action applies its frame without asynchronous I/O"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let fixture = ctx.get::<Fixture>().expect("Content fixture");
        let control = Clipboard::new("copy-draft", "Copy draft", COPY);
        control.copy(&event.input_value, |text| {
            fixture
                .clipboard
                .lock()
                .expect("Clipboard lock")
                .push(text.to_owned());
        });
        refresh_feedback(ctx, &fixture, "Copied draft")
    }
}

fn refresh_feedback(ctx: &Context, fixture: &Fixture, message: &'static str) -> ActionResult {
    let updated = html! { <Text id="fixture-feedback">{message}</Text> };
    fixture
        .mount
        .lock()
        .expect("Content mount lock")
        .as_ref()
        .expect("Current content mount")
        .refresh(ctx, ctx.receiver(), &updated, &["fixture-feedback"])
}

pub(super) fn clipboard_records(core: &NativeCore) -> Vec<String> {
    core.host_context()
        .get::<Fixture>()
        .expect("Content fixture")
        .clipboard
        .lock()
        .expect("Clipboard lock")
        .clone()
}

pub(super) fn activation_count(core: &NativeCore) -> usize {
    core.host_context()
        .get::<Fixture>()
        .expect("Content fixture")
        .activations
        .load(Ordering::Relaxed)
}

pub(super) async fn mount(root: Html) -> (Arc<NativeCore>, DesktopView, WireLimits) {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Fixture {
        root,
        activations: AtomicUsize::new(0),
        mount: Mutex::new(None),
        clipboard: Mutex::new(Vec::new()),
    });
    let mut actions = ActionRegistry::new();
    actions.register(ContentIndex).expect("Register index");
    actions
        .register(ResetSearch)
        .expect("Register the reset action");
    actions
        .register(Feedback)
        .expect("Register feedback action");
    actions.register(CopyDraft).expect("Register copy action");
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let limits = WireLimits::default();
    let bytes = core
        .open_index::<ContentIndex>()
        .await
        .expect("Open content fixture");
    let frame = OwnedFrame::new(bytes, &limits).expect("Verify content frame");
    let view = DesktopView::from_frame(&frame, &limits).expect("Mount fixture");
    (core, view, limits)
}

// WHY: An empty search needs a message and a way to recover.
// WHAT: Read the named empty message and reset the search exactly once.
#[valtron_test]
async fn empty_result_exposes_a_named_reset_action() {
    let empty = Empty::new("no-results", "No projects found").with_action(
        "clear-search",
        "Clear search",
        "host:desktop_content_reset",
    );
    let (core, mut view, limits) = mount(html! { <Stack>{empty.render()}</Stack> }).await;
    let result = find(view.root(), "no-results").expect("Empty result");
    assert_eq!(result.label(), Some("No projects found"));
    tap(&core, &mut view, "clear-search", &limits).await;
    assert_eq!(
        find(view.root(), "reset-result").and_then(|node| node.text()),
        Some("All projects")
    );
    assert_eq!(
        core.host_context()
            .get::<Fixture>()
            .unwrap()
            .activations
            .load(Ordering::Relaxed),
        1
    );
}

// WHY: Pressing a boundary control must leave the current page unchanged.
// WHAT: Next has no activation on the last page. Previous is available.
#[valtron_test]
async fn pagination_disables_the_missing_adjacent_page() {
    let page = Pagination::new(2, 3).expect("Last of three pages");
    let controls = page.render(
        "pages",
        "Previous page",
        "Next page",
        "host:desktop_content_reset",
        "host:desktop_content_reset",
    );
    let (_, view, _) = mount(html! { <Stack>{controls}</Stack> }).await;
    let next = find(view.root(), "pages-next").expect("Next page control");
    assert_eq!(next.label(), Some("Next page"));
    assert!(!next.is_enabled());
    assert!(next.tap_action().is_none());
    let previous = find(view.root(), "pages-previous").expect("Previous page control");
    assert_eq!(previous.label(), Some("Previous page"));
    assert!(previous.is_enabled());
    assert_eq!(
        previous.tap_action().map(|(reference, _)| reference),
        Some("host:desktop_content_reset")
    );
}

// WHY: A removed attachment must stay removed if an old upload reply arrives.
// WHAT: Verify desktop retry availability before, during and after a retry.
#[valtron_test]
async fn attachment_retry_disables_duplicate_activation_and_keeps_removed_state() {
    let mut attachment = Attachment::new(
        "brief",
        "Project brief.pdf",
        "Try upload again",
        "Remove attachment",
        "host:desktop_content_reset",
        "host:desktop_content_reset",
    );
    let rendered = attachment.render().expect("Show failed attachment");
    let (_, failed, _) = mount(html! { <Stack>{rendered}</Stack> }).await;
    let retry = find(failed.root(), "brief-retry").expect("Retry control");
    assert_eq!(retry.label(), Some("Try upload again"));
    assert!(retry.tap_action().is_some());

    let attempt = attachment.retry().expect("Start the retry");
    let rendered = attachment.render().expect("Show retrying attachment");
    let (_, retrying, _) = mount(html! { <Stack>{rendered}</Stack> }).await;
    let retry = find(retrying.root(), "brief-retry").expect("Retry control");
    assert!(!retry.is_enabled());
    assert!(retry.tap_action().is_none());
    assert_eq!(attachment.retry(), None);

    attachment.remove();
    assert!(!attachment.complete(attempt, true));
    assert!(attachment.render().is_none());
}
