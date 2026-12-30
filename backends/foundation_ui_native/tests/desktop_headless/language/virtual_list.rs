//! Observe the named virtual range requested by real desktop scroll input.

use std::{
    num::{NonZeroU32, NonZeroUsize},
    sync::Mutex,
};

use foundation_core::valtron::valtron_test;
use foundation_ui::components::collections::{VirtualList, VirtualListViewport};
use foundation_ui_native::{
    desktop::{px, size, DesktopView, HeadlessDesktop},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{full_view_with_mount, MountedView, RenderPlatform, ViewIds},
};
use gpui::{point, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

const RANGE_ACTION: &str = "host:desktop_virtual_list_range";

struct Fixture {
    list: VirtualList,
    keys: Vec<String>,
    requests: Vec<VirtualListViewport>,
    mount: Option<MountedView>,
}

struct Index;

#[foundation_ui_runtime::view_defaults(name = "desktop_virtual_list_index")]
impl RenderPlatform for Index {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The test action applies its frame without asynchronous I/O"
    )]
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        let state = ctx.get::<Mutex<Fixture>>().expect("Virtual list fixture");
        let mut state = state.lock().expect("Virtual list lock");
        let list = state.list.render(&state.keys, |key| key.to_owned().into());
        let view = html! { <Stack height="100">{list}</Stack> };
        state.mount = full_view_with_mount(ctx, ctx.receiver(), &view, None::<&()>)?;
        Ok(())
    }
}

struct ChangeRange;

#[foundation_ui_runtime::view_defaults(name = "desktop_virtual_list_range")]
impl RenderPlatform for ChangeRange {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The test action applies its frame without asynchronous I/O"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let state = ctx.get::<Mutex<Fixture>>().expect("Virtual list fixture");
        let mut guard = state.lock().expect("Virtual list lock");
        let Fixture {
            list,
            keys,
            requests,
            mount,
        } = &mut *guard;
        let mount = mount.as_mut().expect("Mounted virtual list");
        assert_eq!(event.event_name, "viewport");
        assert!(mount.owns_event("people", &event));
        let viewport = event
            .input_value
            .parse::<VirtualListViewport>()
            .expect("Decode visible range");
        requests.push(viewport);
        assert!(list.update_viewport(keys, viewport));
        let list = list.render(keys, |key| key.to_owned().into());
        mount.replace_named(ctx, ctx.receiver(), "people", &list, None::<&()>)
    }
}

// WHY: Wheel input in a bounded list must request the new rows without losing selection.
// WHAT: Scroll to a distant range through GPUI and return to the same selected row.
#[valtron_test]
async fn desktop_virtual_list_wheel_loads_the_named_range_and_keeps_selection() {
    let keys: Vec<_> = (0..100).map(|i| format!("person-{i}")).collect();
    let mut list = VirtualList::new(
        "people",
        NonZeroUsize::new(5).unwrap(),
        "host:desktop_virtual_select",
    )
    .with_viewport(NonZeroU32::new(20).unwrap(), RANGE_ACTION);
    assert!(list.select(&keys, "person-0"));
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(Fixture {
        list,
        keys,
        requests: Vec::new(),
        mount: None,
    }));
    let mut registry = ActionRegistry::new();
    registry.register(Index).unwrap();
    registry.register(ChangeRange).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, registry).build();
    let view = DesktopView::from_action(&core, "host:desktop_virtual_list_index".into())
        .await
        .unwrap();
    let state = core.host_context().get::<Mutex<Fixture>>().unwrap();
    let mut desktop = HeadlessDesktop::open_with_core(view, Some(core), size(px(320.), px(100.)));
    let wheel = |desktop: &mut HeadlessDesktop, distance| {
        desktop.scroll_event(ScrollEvent {
            position: point(px(40.), px(40.)),
            delta: ScrollDelta::Pixels(point(px(0.), px(distance))),
            modifiers: gpui::Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        desktop.redraw();
    };
    assert!(desktop.named_bounds("person-0").is_some());
    assert!(desktop.named_bounds("person-40").is_none());
    wheel(&mut desktop, -805.);
    let row = desktop
        .named_bounds("person-40")
        .expect("Distant row rendered");
    assert_eq!(row.top(), px(-5.));
    assert!(desktop.named_bounds("person-0").is_none());
    wheel(&mut desktop, 805.);
    assert!(desktop.named_bounds("person-0").is_some());
    let state = state.lock().unwrap();
    assert_eq!(
        state
            .requests
            .iter()
            .map(|request| request.first())
            .collect::<Vec<_>>(),
        [40, 0]
    );
    assert_eq!(state.list.selected(), Some("person-0"));
}

// WHY: A named programmatic reveal must move the host to the rendered range.
// WHAT: Mount a list that reveals a distant key and measure its first row.
#[valtron_test]
async fn virtual_list_reveal_places_the_named_row_in_the_desktop_viewport() {
    let keys: Vec<_> = (0..100).map(|i| format!("person-{i}")).collect();
    let mut list = VirtualList::new(
        "people",
        NonZeroUsize::new(5).unwrap(),
        "host:desktop_virtual_select",
    )
    .with_viewport(NonZeroU32::new(20).unwrap(), RANGE_ACTION);
    assert!(list.reveal(&keys, "person-60"));
    let rendered = list.render(&keys, |key| key.to_owned().into());
    let (_, view, _) =
        super::content::mount(html! { <Stack height="100">{rendered}</Stack> }).await;
    let mut desktop = HeadlessDesktop::open(view, size(px(320.), px(100.)));
    desktop.redraw();
    assert_eq!(
        desktop
            .named_bounds("person-60")
            .expect("Revealed row")
            .top(),
        px(0.),
    );
    assert!(desktop.named_bounds("person-0").is_none());
}

// WHY: A viewport must respect its row limit, and a locked list must not request edits.
// WHAT: Bound an oversized range and verify the disabled frame has no active bindings.
#[valtron_test]
async fn virtual_list_limits_the_range_and_keeps_a_locked_view_inert() {
    let keys: Vec<_> = (0..100).map(|i| format!("person-{i}")).collect();
    let mut list = VirtualList::new(
        "people",
        NonZeroUsize::new(5).unwrap(),
        "host:desktop_virtual_select",
    )
    .with_viewport(NonZeroU32::new(20).unwrap(), RANGE_ACTION);
    for malformed in ["", "1", "1:1", "3:2", "1:2:3", "-1:5", "+1:5"] {
        assert!(malformed.parse::<VirtualListViewport>().is_err());
    }
    assert!(list.update_viewport(&keys, VirtualListViewport::new(15, 90).unwrap()));
    list.set_enabled(false);
    assert!(!list.update_viewport(&keys, VirtualListViewport::new(40, 45).unwrap()));
    assert!(!list.select(&keys, "person-15"));
    let rendered = list.render(&keys, |key| key.to_owned().into());
    let (_, view, _) = super::content::mount(html! { <Stack>{rendered}</Stack> }).await;
    let list = super::dialog::find(view.root(), "people").unwrap();
    assert_eq!(list.children().len(), 5);
    assert_eq!(list.children()[0].name(), Some("person-15"));
    assert!(list.viewport_action().is_none());
    assert!(list.children().iter().all(|row| row.tap_action().is_none()));
}

const SWAP_STALE_ACTION: &str = "host:desktop_virtual_list_swap_stale";

struct StaleSwapFixture {
    list: VirtualList,
    keys: Vec<String>,
    requests: Vec<VirtualListViewport>,
    mount: Option<MountedView>,
}

struct StaleSwapIndex;

#[foundation_ui_runtime::view_defaults(name = "desktop_virtual_list_swap_stale_index")]
impl RenderPlatform for StaleSwapIndex {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The test action applies its frame without asynchronous I/O"
    )]
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        let state = ctx
            .get::<Mutex<StaleSwapFixture>>()
            .expect("Stale swap fixture");
        let mut state = state.lock().expect("Stale swap lock");
        let list = state.list.render(&state.keys, |key| key.to_owned().into());
        let view = html! { <Stack height="100">{list}</Stack> };
        state.mount = full_view_with_mount(ctx, ctx.receiver(), &view, None::<&()>)?;
        Ok(())
    }
}

struct StaleSwapRange;

#[foundation_ui_runtime::view_defaults(name = "desktop_virtual_list_swap_stale")]
impl RenderPlatform for StaleSwapRange {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The test action applies its frame without asynchronous I/O"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let state = ctx
            .get::<Mutex<StaleSwapFixture>>()
            .expect("Stale swap fixture");
        let mut guard = state.lock().expect("Stale swap lock");
        let StaleSwapFixture {
            list,
            keys,
            requests,
            mount,
        } = &mut *guard;
        let mount = mount.as_mut().expect("Mounted virtual list");
        assert_eq!(event.event_name, "viewport");
        let viewport = event
            .input_value
            .parse::<VirtualListViewport>()
            .expect("Decode visible range");
        requests.push(viewport);
        // Replace the named list via PlacementKind::Swap without changing its rendered window.
        let list = list.render(keys, |key| key.to_owned().into());
        mount.replace_named(ctx, ctx.receiver(), "people", &list, None::<&()>)
    }
}

// WHY: Replacing a named virtual list must keep its scroll offset and avoid re-firing viewport requests.
// WHAT: Scroll to a new offset, reply with PlacementKind::Swap keeping the same window, and redraw.
#[valtron_test]
async fn virtual_list_keeps_scroll_handle_and_deduplicates_viewport_across_swap() {
    let keys: Vec<_> = (0..100).map(|i| format!("person-{i}")).collect();
    let list = VirtualList::new(
        "people",
        NonZeroUsize::new(5).unwrap(),
        "host:desktop_virtual_select",
    )
    .with_viewport(NonZeroU32::new(20).unwrap(), SWAP_STALE_ACTION);
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(StaleSwapFixture {
        list,
        keys,
        requests: Vec::new(),
        mount: None,
    }));
    let mut registry = ActionRegistry::new();
    registry.register(StaleSwapIndex).unwrap();
    registry.register(StaleSwapRange).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, registry).build();
    let view = DesktopView::from_action(
        &core,
        "host:desktop_virtual_list_swap_stale_index".into(),
    )
    .await
    .unwrap();
    let state = core
        .host_context()
        .get::<Mutex<StaleSwapFixture>>()
        .unwrap();
    let mut desktop = HeadlessDesktop::open_with_core(view, Some(core), size(px(320.), px(100.)));

    desktop.scroll_to_offset("people", px(-400.));
    desktop.redraw();
    desktop.redraw();

    assert_eq!(
        desktop.vertical_scroll_offset("people"),
        Some(px(-400.)),
        "ScrollHandle offset must survive PlacementKind::Swap without resetting to zero"
    );
    let guard = state.lock().unwrap();
    assert_eq!(
        guard.requests.len(),
        1,
        "Viewport request must deduplicate across PlacementKind::Swap without spinning"
    );
    assert_eq!(guard.requests[0].first(), 20);
}
