//! Drive the public desktop workspace controls through their named actions.

use std::{
    num::NonZeroUsize,
    sync::{Arc, Mutex},
};

use foundation_core::valtron::valtron_test;
use foundation_ui::components::{
    language::{ThemeColors, ThemePalette},
    navigation::{
        Breadcrumb, BreadcrumbItem, NavigationTab, Shell, Sidebar, SidebarEntry, SidebarGroup,
        SidebarMode, Tabs,
    },
    visuals::{DescriptionEntry, DescriptionList},
    Button, Tab,
};
use foundation_ui_native::{
    desktop::{px, size, DesktopView, GeneratedTheme, HeadlessDesktop},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{index_content, template_types::Html, RenderPlatform, ViewIds},
};

const ACTION: &str = "host:workspace_public_action";

#[derive(Clone, Copy)]
enum Example {
    Tabs,
    Shell,
    Sidebar,
    Palette,
}

struct State {
    example: Example,
    tabs: Tabs,
    more: bool,
    selected_count: usize,
    collapsed: bool,
    colors: ThemeColors,
    vertical: bool,
}

impl State {
    fn new(example: Example) -> Self {
        Self {
            example,
            tabs: Tabs::new("workspace-tabs", "home"),
            more: false,
            selected_count: 0,
            collapsed: false,
            colors: ThemeColors::new(ThemePalette::new("paper", "Paper", "paper-palette")),
            vertical: false,
        }
    }
}

fn choice(name: &'static str, title: &'static str) -> NavigationTab {
    NavigationTab::new(name, Tab::new(name, title, ACTION))
}

fn choices() -> [NavigationTab; 4] {
    [
        choice("home", "Home"),
        choice("notes", "Notes"),
        choice("files", "Files"),
        choice("profile", "Profile").with_enabled(false),
    ]
}

fn command(name: &'static str, title: &'static str) -> Button {
    Button::new(name, title, ACTION).with_value(name)
}

fn workspace(state: &State) -> Html {
    let tabs = choices();
    let control = match state.example {
        Example::Tabs => {
            state
                .tabs
                .render_responsive(&tabs, 1, (&command("more", "More"), state.more))
        }
        Example::Shell => Shell::new("test-shell").render(
            &state.tabs,
            &tabs,
            &[
                ("home", html! { <Text id="home-panel">Home feed</Text> }),
                ("notes", html! { <Text id="notes-panel">Notes feed</Text> }),
            ],
        ),
        Example::Sidebar => {
            let selected = state.tabs.selected();
            let routes = [
                SidebarEntry::Route(choice("home", "Home")),
                SidebarEntry::Group(SidebarGroup::new(
                    "documents",
                    "Documents",
                    vec![SidebarEntry::Group(SidebarGroup::new(
                        "project",
                        "Project",
                        vec![SidebarEntry::Route(choice("notes", "Research notes"))],
                    ))],
                )),
            ];
            let sidebar = Sidebar::new(
                "workspace-sidebar",
                SidebarMode::Offcanvas,
                command("toggle-side", "Toggle sidebar"),
            );
            let menu = sidebar.render_grouped(
                state.collapsed,
                selected,
                &routes,
                Some(html! { <Text id="workspace-header">Workspace</Text> }),
                Some(html! { <Text id="workspace-footer">Footer</Text> }),
            );
            let label = if selected == "notes" {
                "Research notes"
            } else {
                "Home"
            };
            let current =
                Breadcrumb::new("workspace-path", false).render(&[BreadcrumbItem::Location(
                    "active-route".into(),
                    label.into(),
                )]);
            html! { <Stack>{menu}{current}</Stack> }
        }
        Example::Palette => {
            let apply = command("apply-palette", "Apply");
            let preview = command("preview-palette", "Preview").render(true);
            let palette = state.colors.render(
                "current-palette",
                "candidate-palette",
                html! { <Stack id="painted-sample" height="28"><Text>Sample</Text></Stack> },
                &apply,
            );
            let shell = state.colors.render_current(
                html! { <Stack id="painted-shell" height="28"><Text>Shell</Text></Stack> },
            );
            let toggle = command("change-layout", "Vertical and Bordered").render(true);
            let entries = [
                DescriptionEntry::Pair {
                    name: "workspace-owner".into(),
                    label: "Owner".into(),
                    value: "Research group".into(),
                    span: NonZeroUsize::MIN,
                },
                DescriptionEntry::Separator(
                    html! { <Text id="workspace-separator">Details</Text> },
                ),
                DescriptionEntry::Pair {
                    name: "workspace-size".into(),
                    label: "Size".into(),
                    value: "Three items".into(),
                    span: NonZeroUsize::MIN,
                },
            ];
            let details = DescriptionList::new("workspace-description", NonZeroUsize::MIN)
                .with_appearance(state.vertical, state.vertical)
                .render(&entries);
            html! { <Stack>{preview}{shell}{palette}{toggle}{details}</Stack> }
        }
    };
    let count = state.selected_count.to_string();
    html! { <Stack>{control}<Text id="selection-count">{count}</Text></Stack> }
}

struct Index;
#[foundation_ui_runtime::view_defaults(name = "workspace_public_index")]
impl RenderPlatform for Index {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        let state = ctx.get::<Mutex<State>>().unwrap();
        let view = workspace(&state.lock().unwrap());
        index_content(ctx, view).await
    }
}

struct Command;
#[foundation_ui_runtime::view_defaults(name = "workspace_public_action")]
impl RenderPlatform for Command {
    async fn web(&self, ctx: &Context, input: Interaction<()>) -> ActionResult {
        let state = ctx.get::<Mutex<State>>().unwrap();
        let view = {
            let mut state = state.lock().unwrap();
            match input.input_value.as_str() {
                "more" => state.more = !state.more,
                "toggle-side" => state.collapsed = !state.collapsed,
                "preview-palette" => {
                    state
                        .colors
                        .preview(ThemePalette::new("ink", "Ink", "ink-palette"));
                }
                "apply-palette" => {
                    assert!(state.colors.apply());
                }
                "change-layout" => state.vertical = !state.vertical,
                key => {
                    if !state.tabs.select(&choices(), key) {
                        return Ok(());
                    }
                    state.selected_count += 1;
                    state.more = false;
                }
            }
            workspace(&state)
        };
        index_content(ctx, view).await
    }
}

async fn open(example: Example) -> (DesktopView, Arc<NativeCore>) {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(State::new(example)));
    let mut actions = ActionRegistry::new();
    actions.register(Index).unwrap();
    actions.register(Command).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, "host:workspace_public_index".into())
        .await
        .unwrap();
    (view, core)
}

fn text(host: &mut HeadlessDesktop, name: &str, expected: &str) {
    assert_eq!(host.named_text(name).as_deref(), Some(expected));
}

// WHY: A resize keeps one selected command and exposes it through the More control.
// WHAT: Move to a narrow viewport, select an enabled overflow item, and widen again.
#[valtron_test]
async fn width_responsive_tabs_keep_the_selected_command_and_skip_a_locked_item() {
    let (view, core) = open(Example::Tabs).await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(960.), px(420.)));
    assert!(host.named_bounds("notes").is_some());
    assert!(host.named_bounds("more").is_none());
    assert!(host.enter_named("notes"));
    text(&mut host, "selection-count", "1");
    host.resize(size(px(420.), px(420.)));
    assert!(host.named_bounds("notes").is_none());
    assert_eq!(host.focused_name().as_deref(), Some("more"));
    assert!(host.enter_named("more"));
    assert!(host.named_bounds("notes").is_some());
    assert!(host.named_bounds("profile").is_some());
    assert!(!host.enter_named("profile"));
    text(&mut host, "selection-count", "1");
    assert!(host.enter_named("files"));
    text(&mut host, "selection-count", "2");
    host.resize(size(px(960.), px(420.)));
    assert!(host.named_bounds("files").is_some());
    assert!(host.named_bounds("more").is_none());
    assert!(host.enter_named("files"));
    text(&mut host, "selection-count", "2");
}

// WHY: A repeated feed selection must not create an extra panel.
// WHAT: Use the selected Shell tab twice and count committed view changes.
#[valtron_test]
async fn shell_selects_and_reselects_one_active_feed_through_native_keys() {
    let (view, core) = open(Example::Shell).await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(640.), px(260.)));
    text(&mut host, "home-panel", "Home feed");
    assert!(host.enter_named("notes"));
    text(&mut host, "notes-panel", "Notes feed");
    assert!(host.named_bounds("home-panel").is_none());
    text(&mut host, "selection-count", "1");
    assert!(host.enter_named("notes"));
    text(&mut host, "notes-panel", "Notes feed");
    assert!(host.named_bounds("home-panel").is_none());
    text(&mut host, "selection-count", "1");
}

// WHY: A nested route keeps its selection while the sidebar closes and reopens.
// WHAT: Choose Research notes, check its breadcrumb and keep the reachable toggle.
#[valtron_test]
async fn grouped_sidebar_keeps_nested_selection_and_slots_after_reopening() {
    let (view, core) = open(Example::Sidebar).await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(640.), px(300.)));
    text(&mut host, "workspace-header", "Workspace");
    text(&mut host, "workspace-footer", "Footer");
    assert!(host.named_bounds("documents").is_some());
    assert!(host.named_bounds("project").is_some());
    assert!(host.enter_named("notes"));
    text(&mut host, "active-route", "Research notes");
    assert!(host.enter_named("toggle-side"));
    assert!(host.named_bounds("notes").is_none());
    assert!(host.named_bounds("workspace-header").is_none());
    assert!(host.enter_named("toggle-side"));
    text(&mut host, "active-route", "Research notes");
    text(&mut host, "workspace-header", "Workspace");
    text(&mut host, "workspace-footer", "Footer");
    assert!(host.named_bounds("notes").is_some());
    text(&mut host, "selection-count", "1");
}

// WHY: A preview changes its own sample before it changes the shell colors.
// WHAT: Observe applied native colors and keep description pairs when layout changes.
#[valtron_test]
async fn palette_and_description_list_update_native_paint_without_changing_the_pairs() {
    let (view, core) = open(Example::Palette).await;
    let theme = GeneratedTheme::from_static("", &[])
        .with_native_manifest(
            r##"{
            "paper-palette": {"background": ["#762145", "#762145"]},
            "ink-palette": {"background": ["#234987", "#234987"]}
        }"##,
        )
        .unwrap();
    let mut host =
        HeadlessDesktop::open_with_theme(view, Some(core), size(px(620.), px(400.)), theme);
    let painted = |host: &mut HeadlessDesktop, name, value| {
        let bounds = host.named_bounds(name).unwrap();
        let point = bounds.center().scale(host.scale_factor());
        let color: gpui::Background = gpui::rgb(value).into();
        assert!(
            host.painted_quads()
                .iter()
                .any(|quad| { quad.bounds.contains(&point) && quad.background == color }),
            "Expected color {value:06x} for {name}"
        );
    };
    painted(&mut host, "painted-sample", 0x0076_2145);
    painted(&mut host, "painted-shell", 0x0076_2145);
    assert!(host.enter_named("preview-palette"));
    painted(&mut host, "painted-sample", 0x0023_4987);
    painted(&mut host, "painted-shell", 0x0076_2145);
    assert_eq!(host.focused_name().as_deref(), Some("preview-palette"));
    assert!(host.enter_named("apply-palette"));
    painted(&mut host, "painted-shell", 0x0023_4987);

    let horizontal = host.named_bounds("workspace-owner").unwrap();
    assert!(host.enter_named("change-layout"));
    let vertical = host.named_bounds("workspace-owner").unwrap();
    let separator = host.named_bounds("workspace-separator").unwrap();
    let next = host.named_bounds("workspace-size").unwrap();
    assert!(vertical.size.height > horizontal.size.height);
    assert!(vertical.bottom() <= separator.origin.y);
    assert!(separator.bottom() <= next.origin.y);
    let list = host
        .named_bounds("workspace-description")
        .unwrap()
        .scale(host.scale_factor());
    assert!(host.painted_quads().iter().any(|quad| {
        quad.bounds.size.width == list.size.width && quad.bounds.bottom() == list.bottom()
    }));
}
