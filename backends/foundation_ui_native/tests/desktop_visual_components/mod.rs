//! Check public controls through the desktop frame and action path.

#![cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]

use std::sync::Arc;

use foundation_core::valtron::valtron_test;
use foundation_ui::components::{
    Button,
    visuals::{Badge, BadgeContent, Tag, TagShape, TagStyle, TagVariant},
};
use foundation_ui_native::{
    NativeCore, NativePlatform,
    desktop::{DesktopNode, DesktopView},
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{RenderPlatform, ViewIds, index_content, template_types::Html},
};
use foundation_ui_wire::{OwnedFrame, WireLimits};

#[cfg(feature = "desktop-headless-tests")]
mod bar_tooltip;
#[cfg(feature = "desktop-headless-tests")]
mod button;
mod carousel;
#[cfg(feature = "desktop-headless-tests")]
mod decorations;
#[cfg(feature = "desktop-headless-tests")]
mod editor_selection;
mod language;
mod live;
mod menus;
mod navigation;
mod navigation_focus;
mod navigation_gestures;
#[cfg(feature = "desktop-headless-tests")]
mod remembered_routes;
#[cfg(feature = "desktop-headless-tests")]
mod server_images;
mod visual_details;
#[cfg(feature = "desktop-headless-tests")]
mod workspace_public;

struct Fixture(Html);
struct FixtureIndex;

#[foundation_ui_runtime::view_defaults(name = "desktop_visual_component_fixture")]
impl RenderPlatform for FixtureIndex {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        let view = ctx.get::<Fixture>().expect("Get the desktop fixture");
        index_content(ctx, view.0.clone()).await
    }
}

async fn mount(view: Html) -> (Arc<NativeCore>, DesktopView) {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Fixture(view));
    let mut actions = ActionRegistry::new();
    actions
        .register(FixtureIndex)
        .expect("Register the fixture");
    actions
        .register(OpenInbox)
        .expect("Register the inbox action");
    actions
        .register(visual_details::ChartUpdate)
        .expect("Register the chart action");
    actions
        .register(navigation::SelectTab)
        .expect("Register tab selection");
    actions
        .register(navigation::OpenDocuments)
        .expect("Register the breadcrumb route");
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let bytes = core
        .open_index::<FixtureIndex>()
        .await
        .expect("Open the fixture");
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(bytes, &limits).expect("Read a valid desktop frame");
    let view = DesktopView::from_frame(&frame, &limits).expect("Mount desktop nodes");
    (core, view)
}

fn named<'a>(node: &'a DesktopNode, name: &str) -> Option<&'a DesktopNode> {
    if node.name() == Some(name) {
        return Some(node);
    }
    node.children().iter().find_map(|child| named(child, name))
}

struct OpenInbox;

#[foundation_ui_runtime::view_defaults(name = "visual_fixture_open_inbox")]
impl RenderPlatform for OpenInbox {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        index_content(ctx, html! { <Text id="inbox-result">Inbox open</Text> }).await
    }
}

fn badge_fixture() -> Html {
    let inbox = Button::new("inbox", "Inbox", "host:visual_fixture_open_inbox").render(true);
    let count = Badge::new("unread-count", "103 unread messages").render(
        inbox,
        BadgeContent::Count {
            value: 103,
            maximum: 99,
        },
    );
    let zero = Badge::new("zero-count", "No unread messages").render(
        html! { <Text>Empty inbox</Text> },
        BadgeContent::Count {
            value: 0,
            maximum: 99,
        },
    );
    let dot = Badge::new("available-dot", "Available")
        .render(html! { <Text>Status</Text> }, BadgeContent::Dot);
    let icon = Badge::new("badge-icon", "Pinned").render(
        html! { <Text>Document</Text> },
        BadgeContent::Icon(html! { <Image id="pin-icon" source="pin.svg" /> }),
    );
    html! { <Stack id="badge-fixture">{count}{zero}{dot}{icon}</Stack> }
}

// WHY: A badge must show its capped count without changing its attached control's action.
// WHAT: The desktop decodes 99+, the Inbox name, and the original registered action.
#[valtron_test]
async fn badge_caps_a_desktop_count_and_preserves_the_attached_action() {
    let (core, view) = mount(badge_fixture()).await;
    let root = view.root();
    let indicator = named(root, "unread-count").expect("Find the unread badge");
    assert_eq!(indicator.text(), Some("99+"));
    assert_eq!(indicator.label(), Some("103 unread messages"));
    assert!(named(root, "zero-count").is_none());
    assert_eq!(named(root, "available-dot").unwrap().text(), Some("●"));
    assert_eq!(
        named(root, "pin-icon").unwrap().image_source(),
        Some("pin.svg")
    );
    let inbox = named(root, "inbox").expect("Find the attached button");
    assert_eq!(inbox.label(), Some("Inbox"));
    let (action, event) = inbox.tap_action().expect("Read the Inbox action");
    let bytes = core
        .trigger(action.into(), event)
        .await
        .expect("Open Inbox")
        .expect("Receive the result");
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(bytes, &limits).expect("Read the Inbox frame");
    let result = DesktopView::from_frame(&frame, &limits).expect("Mount the Inbox frame");
    assert_eq!(
        named(result.root(), "inbox-result").unwrap().text(),
        Some("Inbox open")
    );
}

fn tag_fixture() -> Html {
    let filled = Tag::new("warning-tag", "Warning", TagVariant::Warning).render();
    let outline = Tag::new("warning-outline", "Warning", TagVariant::Warning)
        .with_appearance(TagStyle::Outline, TagShape::Square)
        .render();
    html! { <Stack id="tag-fixture">{filled}{outline}</Stack> }
}

// WHY: A tag must keep its status text when the presentation changes.
// WHAT: The desktop receives matching Warning labels and distinct style choices.
#[valtron_test]
async fn tag_keeps_the_status_text_in_filled_and_outline_appearances() {
    let (_, view) = mount(tag_fixture()).await;
    let filled = named(view.root(), "warning-tag").expect("Find the filled tag");
    let outline = named(view.root(), "warning-outline").expect("Find the outlined tag");
    assert_eq!(filled.text(), Some("Warning"));
    assert_eq!(outline.text(), Some("Warning"));
    assert_eq!(filled.classes(), "tag tag-warning tag-filled tag-rounded");
    assert_eq!(outline.classes(), "tag tag-warning tag-outline tag-square");
}

#[cfg(feature = "desktop-headless-tests")]
mod carousel_motion;
#[cfg(feature = "desktop-headless-tests")]
mod motion_runtime;
