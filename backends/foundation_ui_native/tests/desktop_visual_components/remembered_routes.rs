//! Verify named focus and viewport restoration through real local and server actions.

use std::{
    num::NonZeroUsize,
    sync::{Arc, Mutex},
};

use foundation_core::valtron::valtron_test;
use foundation_ui::components::{
    collections::Scrollbar, navigation::RememberedView, Button, TextInput,
};
use foundation_ui_native::{
    desktop::{px, size, DesktopView, HeadlessDesktop},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin},
    html,
    view::{full_view_with_mount, template_types::Html, MountedView, RenderPlatform, ViewIds},
};

#[derive(Default)]
struct Document {
    list: usize,
    show_detail: bool,
    filters: [String; 2],
    selection: Option<usize>,
    disabled: [Option<usize>; 2],
    removed: [Option<usize>; 2],
    mount: Option<MountedView>,
}

fn origin<const SERVER: bool>() -> Origin {
    if SERVER {
        Origin::Server
    } else {
        Origin::Host
    }
}

fn reference<const SERVER: bool>(action: &str) -> String {
    let prefix = if SERVER { "server" } else { "host" };
    format!("{prefix}:{action}")
}

fn command<const SERVER: bool>(
    name: &'static str,
    label: &'static str,
    value: &'static str,
) -> Html {
    Button::new(
        name,
        label,
        reference::<SERVER>("desktop_remembered_navigate"),
    )
    .with_value(value)
    .render(true)
}

fn screen<const SERVER: bool>(document: &Document) -> Html {
    if document.show_detail {
        let back = command::<SERVER>("route-back", "Back", "back");
        let disable = command::<SERVER>("route-disable", "Disable item", "disable");
        let remove = command::<SERVER>("route-remove", "Remove item", "remove");
        return html! { <Stack id="route-detail">{back}{disable}{remove}</Stack> };
    }
    let first = command::<SERVER>("first-list", "Components", "first");
    let second = command::<SERVER>("second-list", "Stories", "second");
    let filter = TextInput::new("route-filter", "Filter results")
        .with_submit(reference::<SERVER>("desktop_remembered_filter"))
        .render(document.filters[document.list].clone());
    let rows = (0..12)
        .filter(|index| document.removed[document.list] != Some(*index))
        .map(|index| {
            Button::new(
                format!("route-row-{index}"),
                format!("Result {index}"),
                reference::<SERVER>("desktop_remembered_navigate"),
            )
            .with_value(format!("row-{index}"))
            .render(document.disabled[document.list] != Some(index))
        });
    let scroll = Scrollbar::new("route-list", 12, 3).render_rows(rows);
    let panel = html! { <Stack>{filter}<Stack height="112">{scroll}</Stack></Stack> };
    let route = if document.list == 0 {
        "route-components"
    } else {
        "route-stories"
    };
    let panel = RememberedView::new(route).render(panel);
    html! { <Stack><Stack axis="horizontal">{first}{second}</Stack>{panel}</Stack> }
}

fn commit<const SERVER: bool>(ctx: &Context, doc: &mut Document) -> ActionResult {
    let view = screen::<SERVER>(doc);
    doc.mount = full_view_with_mount(ctx, ctx.receiver(), &view, None::<&()>)?;
    Ok(())
}

struct Index<const SERVER: bool>;
#[foundation_ui_runtime::view_defaults(name = "desktop_remembered_index")]
impl<const SERVER: bool> RenderPlatform for Index<SERVER> {
    fn origin() -> Option<Origin> {
        Some(origin::<SERVER>())
    }
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The test action applies its frame without asynchronous I/O"
    )]
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        let doc = ctx.get::<Mutex<Document>>().unwrap();
        let mut doc = doc.lock().unwrap();
        commit::<SERVER>(ctx, &mut doc)
    }
}

struct Navigate<const SERVER: bool>;
#[foundation_ui_runtime::view_defaults(name = "desktop_remembered_navigate")]
impl<const SERVER: bool> RenderPlatform for Navigate<SERVER> {
    fn origin() -> Option<Origin> {
        Some(origin::<SERVER>())
    }
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The test action applies its frame without asynchronous I/O"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let doc = ctx.get::<Mutex<Document>>().unwrap();
        let mut doc = doc.lock().unwrap();
        let list = doc.list;
        let name = match event.input_value.as_str() {
            "first" => "first-list".into(),
            "second" => "second-list".into(),
            "back" => "route-back".into(),
            "disable" => "route-disable".into(),
            "remove" => "route-remove".into(),
            row => format!("route-{row}"),
        };
        assert!(doc.mount.as_ref().unwrap().owns_event(&name, &event));
        match event.input_value.as_str() {
            "first" => doc.list = 0,
            "second" => doc.list = 1,
            "back" => doc.show_detail = false,
            "disable" => doc.disabled[list] = doc.selection,
            "remove" => doc.removed[list] = doc.selection,
            row => {
                doc.selection = Some(row.strip_prefix("row-").unwrap().parse().unwrap());
                doc.show_detail = true;
            }
        }
        commit::<SERVER>(ctx, &mut doc)
    }
}

struct Filter<const SERVER: bool>;
#[foundation_ui_runtime::view_defaults(name = "desktop_remembered_filter")]
impl<const SERVER: bool> RenderPlatform for Filter<SERVER> {
    fn origin() -> Option<Origin> {
        Some(origin::<SERVER>())
    }
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The test action applies its frame without asynchronous I/O"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let doc = ctx.get::<Mutex<Document>>().unwrap();
        let mut doc = doc.lock().unwrap();
        assert!(doc
            .mount
            .as_ref()
            .unwrap()
            .owns_event("route-filter", &event));
        let list = doc.list;
        doc.filters[list] = event.input_value;
        commit::<SERVER>(ctx, &mut doc)
    }
}

fn registry<const SERVER: bool>() -> ActionRegistry {
    let mut registry = ActionRegistry::new();
    registry.register(Index::<SERVER>).unwrap();
    registry.register(Navigate::<SERVER>).unwrap();
    registry.register(Filter::<SERVER>).unwrap();
    registry
}

async fn open<const SERVER: bool>() -> (DesktopView, Arc<NativeCore>) {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(Document::default()));
    let core = if SERVER {
        let client = foundation_core::env::host();
        NativeCore::builder(NativePlatform::Desktop, client, ActionRegistry::new())
            .build_with_local_service(ctx, registry::<true>())
            .unwrap()
    } else {
        NativeCore::builder(NativePlatform::Desktop, ctx, registry::<false>()).build()
    };
    let view = DesktopView::from_action(&core, reference::<SERVER>("desktop_remembered_index"))
        .await
        .unwrap();
    (view, core)
}

async fn verify<const SERVER: bool>() {
    let (view, core) = open::<SERVER>().await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(420.), px(260.)));
    let initial = host.named_bounds("route-row-3").unwrap().origin.y;
    let activate = |host: &mut HeadlessDesktop, name: &str| {
        assert!(host.enter_named(name), "Activate {name}");
    };
    let filter = |host: &mut HeadlessDesktop, text| {
        assert!(host.focus_named("route-filter"));
        host.press_key(text);
        host.press_key("enter");
    };

    filter(&mut host, "a");
    host.scroll_to_offset("route-list", px(-96.));
    let first_y = host.named_bounds("route-row-3").unwrap().origin.y;
    assert!(first_y < initial);
    assert!(host.focus_named("route-row-3"));
    activate(&mut host, "second-list");
    assert_eq!(host.named_bounds("route-row-3").unwrap().origin.y, initial);
    filter(&mut host, "b");
    host.scroll_to_offset("route-list", px(-144.));
    let second_y = host.named_bounds("route-row-3").unwrap().origin.y;
    assert!(second_y < first_y);

    activate(&mut host, "first-list");
    assert_eq!(host.named_value("route-filter").as_deref(), Some("a"));
    assert_eq!(host.named_bounds("route-row-3").unwrap().origin.y, first_y);
    assert_eq!(host.focused_name().as_deref(), Some("route-row-3"));
    host.press_key("enter");
    assert!(host.named_bounds("route-detail").is_some());
    activate(&mut host, "route-back");
    assert_eq!(host.focused_name().as_deref(), Some("route-row-3"));
    assert_eq!(host.named_bounds("route-row-3").unwrap().origin.y, first_y);

    host.press_key("enter");
    activate(&mut host, "route-disable");
    activate(&mut host, "route-back");
    assert_ne!(host.focused_name().as_deref(), Some("route-row-3"));
    assert!(!host.focus_named("route-row-3"));

    activate(&mut host, "route-row-4");
    activate(&mut host, "route-remove");
    activate(&mut host, "route-back");
    assert_ne!(host.focused_name().as_deref(), Some("route-row-4"));
    assert!(host.named_bounds("route-row-4").is_none());
    activate(&mut host, "second-list");
    assert_eq!(host.named_value("route-filter").as_deref(), Some("b"));
    assert_eq!(host.named_bounds("route-row-3").unwrap().origin.y, second_y);
}

// WHY: Route history must isolate filters, viewport anchors and focus.
// WHAT: Open two lists, detail and Back with named local actions.
#[valtron_test]
async fn local_named_routes_restore_filter_scroll_and_focus() {
    verify::<false>().await;
}

// WHY: Server replies must restore the same client-side history as local replies.
// WHAT: Repeat the route sequence through a negotiated server dispatcher.
#[valtron_test]
async fn server_named_routes_restore_filter_scroll_and_focus() {
    verify::<true>().await;
}

// WHY: An inactive view beyond the configured history must not regain stale state.
// WHAT: Save two inactive routes with a one-route limit, then revisit the older route.
#[valtron_test]
async fn configured_route_capacity_releases_the_oldest_inactive_view() {
    let (view, core) = open::<false>().await;
    let mut host = HeadlessDesktop::open_with_route_history_capacity(
        view,
        Some(core),
        size(px(420.), px(260.)),
        NonZeroUsize::MIN,
    );
    let initial = host.named_bounds("route-row-3").unwrap().origin.y;
    host.scroll_to_offset("route-list", px(-96.));
    assert!(host.focus_named("route-row-3"));
    assert!(host.enter_named("second-list"));
    host.scroll_to_offset("route-list", px(-144.));
    let second = host.named_bounds("route-row-3").unwrap().origin.y;
    assert!(host.enter_named("route-row-3"));
    assert!(host.enter_named("route-back"));
    assert_eq!(host.named_bounds("route-row-3").unwrap().origin.y, second);
    assert!(host.enter_named("first-list"));
    assert_eq!(host.named_bounds("route-row-3").unwrap().origin.y, initial);
    assert_ne!(host.focused_name().as_deref(), Some("route-row-3"));
}
