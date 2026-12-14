#![cfg(feature = "desktop-headless-tests")]

use std::sync::{Arc, Mutex};

use foundation_core::valtron::valtron_test;
use foundation_ui::components::{
    navigation::{
        Accordion, AccordionItem, Breadcrumb, BreadcrumbItem, Collapsible, NavigationTab, Shell,
        Tabs, Welcome,
    },
    Button, Tab,
};
use foundation_ui_native::{
    desktop::{px, size, DesktopView, HeadlessDesktop},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{index_content, RenderPlatform, ViewIds},
};
use foundation_ui_wire::{OwnedFrame, WireLimits};

use super::{mount, named};

const DISCLOSURE: &str = "host:desktop_disclosure_focus_fixture";
const TABS: &str = "host:desktop_tabs_focus_fixture";

async fn mount_action<A>(
    action: A,
    context: foundation_context::Ctx,
    reference: &str,
) -> (Arc<NativeCore>, DesktopView)
where
    A: foundation_ui_runtime::action::Action<String>,
{
    context.store(ViewIds::default());
    let mut actions = ActionRegistry::new();
    actions.register(action).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, context, actions).build();
    let view = DesktopView::from_action(&core, reference.into())
        .await
        .unwrap();
    (core, view)
}

async fn action_frame(core: &NativeCore, view: &DesktopView, control: &str) -> OwnedFrame {
    let (action, event) = named(view.root(), control).unwrap().tap_action().unwrap();
    let bytes = core.trigger(action.into(), event).await.unwrap().unwrap();
    OwnedFrame::new(bytes, &WireLimits::default()).unwrap()
}

struct DisclosureFixture(bool, Mutex<Option<String>>);
struct DisclosureView;

#[foundation_ui_runtime::view_defaults(name = "desktop_disclosure_focus_fixture")]
impl RenderPlatform for DisclosureView {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let fixture = ctx.get::<DisclosureFixture>().unwrap();
        let selected = {
            let mut selected = fixture.1.lock().unwrap();
            if !event.input_value.is_empty() {
                *selected = if selected.as_ref() == Some(&event.input_value) {
                    None
                } else {
                    Some(event.input_value)
                };
            }
            selected.clone()
        };
        let trigger = |name, label, value| Button::new(name, label, DISCLOSURE).with_value(value);
        let notes = Collapsible::new(
            "notes",
            "notes-panel",
            trigger("notes-trigger", "Notes", "notes"),
        )
        .with_retained_content(true);
        let notes_content = html! { <Stack>
            <Button id="locked-notes" enabled="false">Locked</Button>
            <Button id="note-command" on:tap={DisclosureView}>Open note</Button>
        </Stack> };
        let view = if fixture.0 {
            let items = [
                AccordionItem::new("notes", notes, notes_content),
                AccordionItem::new(
                    "photos",
                    Collapsible::new(
                        "photos",
                        "photos-panel",
                        trigger("photos-trigger", "Photos", "photos"),
                    ),
                    html! { <Text>Photos</Text> },
                ),
            ];
            let mut accordion = Accordion::new("accordion", false);
            if let Some(selected) = selected.as_deref() {
                accordion.toggle(&items, selected);
            }
            accordion.render(&items)
        } else {
            notes.render(selected.as_deref() == Some("notes"), true, notes_content)
        };
        index_content(ctx, view).await
    }
}

async fn disclosure(accordion: bool, initially_open: bool) -> (Arc<NativeCore>, DesktopView) {
    let ctx = foundation_core::env::host();
    ctx.store(DisclosureFixture(
        accordion,
        Mutex::new(initially_open.then(|| "notes".into())),
    ));
    mount_action(DisclosureView, ctx, DISCLOSURE).await
}

#[valtron_test]
async fn accordion_keeps_the_trigger_and_tabs_through_enabled_content() {
    let (core, view) = disclosure(true, false).await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(460.0), px(260.0)));
    assert!(host.focus_named("notes-trigger"));
    host.press_key("enter");
    host.redraw();
    assert_eq!(host.focused_name().as_deref(), Some("notes-trigger"));
    host.press_key("tab");
    assert_eq!(host.focused_name().as_deref(), Some("note-command"));
    host.press_key("tab");
    assert_eq!(host.focused_name().as_deref(), Some("photos-trigger"));
}

#[valtron_test]
async fn collapsible_closing_around_focused_content_restores_the_named_trigger() {
    let (core, view) = disclosure(false, true).await;
    let closing = action_frame(&core, &view, "notes-trigger").await;
    let mut host = HeadlessDesktop::open(view, size(px(460.0), px(260.0)));
    assert!(host.focus_named("note-command"));
    host.apply_frame(&closing, &WireLimits::default()).unwrap();
    assert_eq!(host.focused_name().as_deref(), Some("notes-trigger"));
    assert!(host.named_bounds("note-command").is_none());
}

#[valtron_test]
async fn breadcrumb_uses_a_link_role_and_mirrors_the_measured_order() {
    let (_, view) = mount(Breadcrumb::new("crumbs", true).render(&[
        BreadcrumbItem::Route(
            Button::new("documents", "Documents", "host:visual_fixture_open_inbox"),
            true,
        ),
        BreadcrumbItem::Location("current-page".into(), "Notes".into()),
    ]))
    .await;
    assert_eq!(
        named(view.root(), "crumbs").unwrap().children()[1].text(),
        Some("‹")
    );
    let tree: serde_json::Value =
        serde_json::from_str(&HeadlessDesktop::accessibility_tree(view.clone()).unwrap()).unwrap();
    let host = HeadlessDesktop::open(view, size(px(480.0), px(140.0)));
    let documents = host.named_bounds("documents").unwrap().center().x;
    let notes = host.named_bounds("current-page").unwrap().center().x;
    assert!(
        documents > notes,
        "The first logical route starts at the right"
    );
    let route = tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .map(|node| &node["aria"])
        .find(|node| node["label"] == "Documents")
        .expect("Expose the named route");
    assert_eq!(route["role"], "Link");
}

struct TabsFixture(Mutex<String>);
struct TabsView;

#[foundation_ui_runtime::view_defaults(name = "desktop_tabs_focus_fixture")]
impl RenderPlatform for TabsView {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let selected = ctx.get::<TabsFixture>().unwrap();
        let selected = {
            let mut selected = selected.0.lock().unwrap();
            if !event.input_value.is_empty() {
                *selected = event.input_value;
            }
            selected.clone()
        };
        let options = [
            NavigationTab::new("home", Tab::new("home-tab", "Home", TABS)),
            NavigationTab::new("locked", Tab::new("locked-tab", "Locked", TABS))
                .with_enabled(false),
            NavigationTab::new("notes", Tab::new("notes-tab", "Notes", TABS)),
        ];
        let content = Shell::new("workspace").render(
            &Tabs::new("workspace-tabs", selected),
            &options,
            &[
                (
                    "home",
                    html! { <Stack id="home-panel"><TextInput id="home-draft" /></Stack> },
                ),
                (
                    "notes",
                    html! { <Stack id="notes-panel"><TextInput id="notes-draft" /></Stack> },
                ),
            ],
        );
        index_content(ctx, content).await
    }
}

async fn tabs() -> (Arc<NativeCore>, DesktopView) {
    let ctx = foundation_core::env::host();
    ctx.store(TabsFixture(Mutex::new("home".into())));
    mount_action(TabsView, ctx, TABS).await
}

#[valtron_test]
async fn tabs_move_focus_past_locked_without_selecting_until_space() {
    let (core, view) = tabs().await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(480.0), px(240.0)));
    assert!(host.focus_named("home-tab"));
    host.press_key("right");
    assert_eq!(host.focused_name().as_deref(), Some("notes-tab"));
    assert!(host.named_bounds("home-panel").is_some());
    host.press_key("space");
    host.redraw();
    assert!(host.named_bounds("notes-panel").is_some());
    assert_eq!(host.focused_name().as_deref(), Some("notes-tab"));
}

#[valtron_test]
async fn tabs_restore_the_last_named_child_when_the_panel_returns() {
    let (core, view) = tabs().await;
    let away = action_frame(&core, &view, "notes-tab").await;
    let limits = WireLimits::default();
    let notes = DesktopView::from_frame(&away, &limits).unwrap();
    let back = action_frame(&core, &notes, "home-tab").await;
    let mut host = HeadlessDesktop::open(view, size(px(480.0), px(240.0)));
    assert!(host.focus_named("home-draft"));
    host.apply_frame(&away, &limits).unwrap();
    assert!(host.focus_named("notes-draft"));
    host.apply_frame(&back, &limits).unwrap();
    assert_eq!(host.focused_name().as_deref(), Some("home-draft"));
}

#[valtron_test]
async fn welcome_copies_selectable_introduction_from_its_named_scroll_region() {
    let introduction = (1..=24)
        .map(|line| format!("Instruction {line}: open Notes or Photos."))
        .collect::<Vec<_>>()
        .join("\n");
    let (_, view) = mount(
        Welcome::new("welcome", "welcome-scroll")
            .render(html! { <Text id="welcome-introduction">{introduction.clone()}</Text> }),
    )
    .await;
    let mut host = HeadlessDesktop::open(view, size(px(320.0), px(140.0)));
    assert!(host.focus_named("welcome-introduction"));
    let (select, copy) = if cfg!(target_os = "macos") {
        ("cmd-a", "cmd-c")
    } else {
        ("ctrl-a", "ctrl-c")
    };
    host.press_key(select);
    let viewport = host.named_bounds("welcome-scroll").unwrap();
    let before = host.named_bounds("welcome-introduction").unwrap();
    host.scroll_event(gpui::ScrollEvent {
        position: viewport.center(),
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.0), px(-85.0))),
        ..Default::default()
    });
    let after = host.named_bounds("welcome-introduction").unwrap();
    assert!(
        after.top() < before.top(),
        "Scroll from {before:?} to {after:?} in {viewport:?}"
    );
    host.press_key(copy);
    assert_eq!(
        host.clipboard_text().as_deref(),
        Some(introduction.as_str())
    );
}
