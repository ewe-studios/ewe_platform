//! Demonstrate desktop workspace controls with independent named state.

mod accordion;
mod disclosure;
mod dock;
mod grid_layout;
mod group_box;
mod resizable;
mod reveal_tab_focus_gallery;
mod separator_gallery;
pub mod shell_gallery;
mod sidebar;
mod status_bar_gallery;
mod welcome_gallery;

use crate::{
    components::{
        navigation::{
            Breadcrumb, BreadcrumbItem, Collapsible, NavigationTab, RevealTabFocus, Separator,
            SeparatorAxis, Shell, StatusBar, Tabs, Welcome,
        },
        Button, Switch, Tab, TextInput,
    },
    shared::ui_base::SwitchState,
};
use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{
        template_types::{Html, HtmlText},
        typed_action_reference, RenderPlatform,
    },
};
use foundation_ui_wire::{MountSurface, Platform};

use super::{
    sample_actions::{self, Family, Update},
    Category, Panel, Site,
};
use crate::stories::explorer::document::{input_error, with_state, Document};

#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The controls store independent sample choices"
)]
pub(super) struct State {
    accordion: accordion::Gallery,
    disclosures: disclosure::Gallery,
    preview_documents: bool,
    breadcrumb_selection: Option<Selection>,
    outer_open: bool,
    inner_open: bool,
    dock: dock::Gallery,
    grid_layout: grid_layout::Gallery,
    group_box: group_box::Gallery,
    resizable: resizable::Gallery,
    separator_result: &'static str,
    shell_feed: &'static str,
    shell_changes: usize,
    sidebar: sidebar::SidebarState,
    status_start: bool,
    status_end: bool,
    welcome_open: bool,
    fields: [String; 14],
    status_gallery: status_bar_gallery::Gallery,
    welcome_gallery: welcome_gallery::Gallery,
    shell_gallery: shell_gallery::Gallery,
}

impl Default for State {
    fn default() -> Self {
        Self {
            accordion: accordion::Gallery::default(),
            disclosures: disclosure::Gallery::default(),
            preview_documents: false,
            breadcrumb_selection: None,
            outer_open: false,
            inner_open: false,
            dock: dock::Gallery::default(),
            grid_layout: grid_layout::Gallery::default(),
            group_box: group_box::Gallery::default(),
            resizable: resizable::Gallery::default(),
            separator_result: "Choose an action",
            shell_feed: "activity",
            shell_changes: 0,
            sidebar: sidebar::SidebarState::default(),
            status_start: true,
            status_end: true,
            welcome_open: false,
            fields: Default::default(),
            status_gallery: status_bar_gallery::Gallery::default(),
            welcome_gallery: welcome_gallery::Gallery::default(),
            shell_gallery: shell_gallery::Gallery::default(),
        }
    }
}

struct Navigation;

#[derive(Debug)]
enum Selection {
    Documents,
    Projects,
    Current,
}

impl Family for Navigation {
    const ACTION: &'static str = "change_explorer_navigation_sample";

    fn change(
        doc: &mut Document,
        key: &str,
        command: &str,
    ) -> Result<Update, ErrorTrace<ActionError>> {
        if key == "Breadcrumb" {
            let site = Site::for_panel(doc, key)?;
            let state = &mut doc.panel_state.navigation;
            match (site, command) {
                (Site::Preview, "documents") => state.preview_documents = true,
                (Site::Preview, "home") => state.preview_documents = false,
                (Site::Detail, "documents") => {
                    state.breadcrumb_selection = Some(Selection::Documents);
                }
                (Site::Detail, "projects") => {
                    state.breadcrumb_selection = Some(Selection::Projects);
                }
                (Site::Detail, "current") => state.breadcrumb_selection = Some(Selection::Current),
                _ => return Err(input_error("Choose a link on the visible path")),
            }
            return Ok(Update::Replace);
        }
        let state = &mut doc.panel_state.navigation;
        match (key, command) {
            ("Accordion", command) => state.accordion.change(command)?,
            ("Collapsible", "outer") => state.outer_open = !state.outer_open,
            ("Collapsible", "inner") => state.inner_open = !state.inner_open,
            ("Collapsible", "reset") => {
                state.outer_open = false;
                state.inner_open = false;
            }
            ("Collapsible", command) => state.disclosures.toggle(command)?,
            ("Dock", command) => state.dock.change(command)?,
            ("GridLayout", command) => state.grid_layout.change(command)?,
            ("GroupBox", command) => state.group_box.change(command)?,
            ("Resizable", command) => state.resizable.change(command)?,
            ("Separator", "overview") => state.separator_result = "Selected Overview",
            ("Separator", "docs") => state.separator_result = "Selected Documentation",
            ("Separator", "reset") => state.separator_result = "Choose an action",
            ("Shell", "activity" | "events") => {
                let next = if command == "activity" {
                    "activity"
                } else {
                    "events"
                };
                if state.shell_feed == next {
                    return Ok(Update::None);
                }
                state.shell_feed = next;
                state.shell_changes += 1;
            }
            ("Shell", "reset") => {
                state.shell_feed = "activity";
                state.shell_changes = 0;
            }
            ("Sidebar", command) => state.sidebar.change(command)?,
            ("StatusBar", "start") => state.status_start = !state.status_start,
            ("StatusBar", "end") => state.status_end = !state.status_end,
            ("StatusBar", "reset") => {
                state.status_start = true;
                state.status_end = true;
            }
            ("Welcome", "open") => state.welcome_open = true,
            ("Welcome", "reset") => state.welcome_open = false,
            ("RevealTabFocus", "reset") => state.fields = Default::default(),
            _ => return Err(input_error("Choose a navigation sample command")),
        }
        Ok(Update::Replace)
    }

    fn change_mobile(
        doc: &mut Document,
        key: &str,
        command: &str,
    ) -> Result<Update, ErrorTrace<ActionError>> {
        if key == "Sidebar" {
            doc.panel_state.navigation.sidebar.change_mobile(command)?;
            return Ok(Update::Replace);
        }
        Self::change(doc, key, command)
    }
}

pub(super) fn render_sidebar<const SERVER: bool>(
    doc: &Document,
    ctx: &Ctx,
    platform: Platform,
) -> Html {
    sidebar::render_for_platform::<SERVER>(&doc.panel_state.navigation.sidebar, ctx, platform)
}

fn b<const SERVER: bool>(key: &str, command: &str, label: impl Into<HtmlText>) -> Html {
    button::<SERVER>(key, command, label).render(true)
}

fn button<const SERVER: bool>(key: &str, command: &str, label: impl Into<HtmlText>) -> Button {
    sample_actions::button::<SERVER, Navigation>(key, command, label)
}

fn tab<const SERVER: bool>(key: &str, command: &str, label: impl Into<HtmlText>) -> NavigationTab {
    let tab = Tab::new(
        sample_actions::name(key, command),
        label,
        sample_actions::action::<SERVER, Navigation>(),
    );
    let tab = if SERVER { tab.with_action_state() } else { tab };
    NavigationTab::new(sample_actions::value(key, command), tab)
}

fn render<const SERVER: bool>(
    doc: &Document,
    ctx: &Ctx,
    surface: MountSurface,
    site: Site,
    key: &'static str,
) -> Html {
    let state = &doc.panel_state.navigation;
    let detail = matches!(site, Site::Detail);
    let mobile = crate::stories::explorer::document::is_mobile_platform(ctx);
    let demo = match key {
        "Accordion" => return state.accordion.render::<SERVER>(detail, surface),
        "Breadcrumb" if detail => {
            return breadcrumb_gallery::<SERVER>(state, ctx, doc.locale().direction() == "rtl");
        }
        "Breadcrumb" => breadcrumb_preview::<SERVER>(state, ctx, doc.locale().direction() == "rtl"),
        "Collapsible" if detail => {
            return state.disclosures.render::<SERVER>();
        }
        "Collapsible" => collapsible::<SERVER>(state, ctx),
        "Dock" if detail => return state.dock.render::<SERVER>(true, mobile),
        "Dock" => state.dock.render::<SERVER>(false, mobile),
        "GridLayout" if detail => return state.grid_layout.render::<SERVER>(true, mobile),
        "GridLayout" => state.grid_layout.render::<SERVER>(false, mobile),
        "GroupBox" if detail => return state.group_box.render::<SERVER>(true),
        "GroupBox" => state.group_box.render::<SERVER>(false),
        "Resizable" if detail => return state.resizable.render::<SERVER>(true, mobile),
        "Resizable" => state.resizable.render::<SERVER>(false, mobile),
        "Separator" if detail => return separator_gallery::render_detail(),
        "Separator" => separator::<SERVER>(state, ctx, detail),
        "Shell" if detail => return state.shell_gallery.render::<SERVER>(),
        "Shell" => shell::<SERVER>(state),
        "Sidebar" if detail => return sidebar::render::<SERVER>(&state.sidebar, ctx, true),
        "Sidebar" => sidebar::render::<SERVER>(&state.sidebar, ctx, false),
        "StatusBar" if detail => return state.status_gallery.render::<SERVER>(),
        "StatusBar" => status_bar::<SERVER>(state, ctx, detail),
        "Welcome" if detail => return state.welcome_gallery.render::<SERVER>(),
        "Welcome" => welcome::<SERVER>(state, ctx, detail),
        "RevealTabFocus" if detail => {
            return reveal_tab_focus_gallery::render_detail(
                &state.fields,
                &gesture_action::<SERVER>(),
                SERVER,
            );
        }
        "RevealTabFocus" => reveal::<SERVER>(state, detail),
        _ => unreachable!("An active navigation panel has a registered renderer"),
    };
    let reset = (detail || key == "Collapsible")
        .then(|| b::<SERVER>(key, "reset", foundation_i18n::text!(ctx, "Reset")));
    let id = sample_actions::name(key, "demo");
    foundation_ui_runtime::html! { <Stack id={id} spacing="8">{demo}{reset}</Stack> }
}

fn toggle<const SERVER: bool>(name: &'static str, label: &'static str, checked: bool) -> Html {
    let toggle = Switch::new(name, label, gesture_action::<SERVER>());
    let toggle = if SERVER {
        toggle.with_action_state()
    } else {
        toggle
    };
    toggle.render(SwitchState {
        checked,
        enabled: true,
    })
}

fn breadcrumb_gallery<const SERVER: bool>(state: &State, ctx: &Ctx, rtl: bool) -> Html {
    let path = |id| {
        Breadcrumb::new(id, rtl).with_chevrons(
            "/explorer-media/chevron-left.svg",
            "/explorer-media/chevron-right.svg",
        )
    };
    let home = foundation_i18n::text!(ctx, "Home");
    let documents = foundation_i18n::text!(ctx, "Documents");
    let projects = foundation_i18n::text!(ctx, "Projects");
    let current = foundation_i18n::text!(ctx, "Current");
    let plain = path("breadcrumb-default").render(&[
        BreadcrumbItem::Location("breadcrumb-default-home".into(), home.clone().into()),
        BreadcrumbItem::Location(
            "breadcrumb-default-documents".into(),
            documents.clone().into(),
        ),
        BreadcrumbItem::Location(
            "breadcrumb-default-projects".into(),
            projects.clone().into(),
        ),
    ]);
    let report = state.breadcrumb_selection.as_ref().map(|selection| {
        let selection = match selection {
            Selection::Documents => &documents,
            Selection::Projects => &projects,
            Selection::Current => &current,
        };
        let text = foundation_i18n::text!(ctx, "Selected: {selection}", selection = selection);
        foundation_ui_runtime::html! {<Text id="breadcrumb-result" class="breadcrumb-report">{text}</Text>}
    });
    let interactive = path("breadcrumb-interactive").render(&[
        BreadcrumbItem::Location("breadcrumb-home".into(), home.into()),
        BreadcrumbItem::Route(button::<SERVER>("Breadcrumb", "documents", documents), true),
        BreadcrumbItem::Route(button::<SERVER>("Breadcrumb", "projects", projects), true),
        BreadcrumbItem::Route(button::<SERVER>("Breadcrumb", "current", current), true),
    ]);
    foundation_ui_runtime::html! {
        <Stack id="breadcrumb-demo" class="example-block" spacing="48">
            <Stack class="example-block" spacing="0">
                <Text id="breadcrumb-default-title" class="att-heading">Default</Text>
                <Text id="breadcrumb-default-description" class="att-caption">Shows the current location in a hierarchy.</Text>
                <Stack id="breadcrumb-default-frame" class="att-frame" align="center">{plain}</Stack>
            </Stack>
            <Stack class="example-block" spacing="0">
                <Text id="breadcrumb-interactive-title" class="att-heading">Interactive</Text>
                <Text id="breadcrumb-interactive-description" class="att-caption">Earlier levels can respond to navigation clicks.</Text>
                <Stack id="breadcrumb-interactive-frame" class="att-frame" spacing="16" align="center">{interactive}{report}</Stack>
            </Stack>
        </Stack>
    }
}

fn breadcrumb_preview<const SERVER: bool>(state: &State, ctx: &Ctx, rtl: bool) -> Html {
    let sample = Breadcrumb::new("breadcrumb-sample", rtl).render(&[
        BreadcrumbItem::Route(
            button::<SERVER>("Breadcrumb", "home", foundation_i18n::text!(ctx, "Home")),
            true,
        ),
        BreadcrumbItem::Route(
            button::<SERVER>(
                "Breadcrumb",
                "documents",
                foundation_i18n::text!(ctx, "Documents"),
            ),
            true,
        ),
        BreadcrumbItem::Location("breadcrumb-current".into(), "Report".into()),
    ]);
    let status = if state.preview_documents {
        "Selected: Documents"
    } else {
        "Selected: Home"
    };
    foundation_ui_runtime::html! { <Stack>{sample}<Text id="breadcrumb-result">{status}</Text></Stack> }
}

fn collapsible<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let nested = Collapsible::new(
        "collapsible-nested",
        "collapsible-inner-content",
        button::<SERVER>(
            "Collapsible",
            "inner",
            foundation_i18n::text!(ctx, "Project details"),
        ),
    )
    .with_retained_content(true)
    .render(
        state.inner_open,
        true,
        foundation_ui_runtime::html! { <Text>Project notes</Text> },
    );
    Collapsible::new(
        "collapsible-sample",
        "collapsible-outer-content",
        button::<SERVER>(
            "Collapsible",
            "outer",
            foundation_i18n::text!(ctx, "Workspace"),
        ),
    )
    .with_retained_content(true)
    .render(state.outer_open, true, nested)
}

fn separator<const SERVER: bool>(state: &State, _ctx: &Ctx, detail: bool) -> Html {
    let first = b::<SERVER>("Separator", "overview", "Overview");
    let second = b::<SERVER>("Separator", "docs", "Documentation");
    let between = Separator::new("separator-contextual", SeparatorAxis::Vertical, true)
        .render(Some("or".into()));
    let line = detail.then(|| {
        Separator::new(
            "separator-horizontal-sample",
            SeparatorAxis::Horizontal,
            false,
        )
        .render(Some("Section".into()))
    });
    let result = state.separator_result;
    foundation_ui_runtime::html! {
        <Stack spacing="8"><Stack axis="horizontal" spacing="8">{first}{between}{second}</Stack>
            {line}<Text id="separator-result">{result}</Text>
        </Stack>
    }
}

fn shell<const SERVER: bool>(state: &State) -> Html {
    let activity = sample_actions::value("Shell", "activity");
    let events = sample_actions::value("Shell", "events");
    let tabs = Tabs::new(
        "shell-tabs",
        sample_actions::value("Shell", state.shell_feed),
    );
    let workspace = Shell::new("shell-sample").render(
        &tabs, &[tab::<SERVER>("Shell", "activity", "Activity"), tab::<SERVER>("Shell", "events", "Events")],
        &[
            (activity.as_str(), foundation_ui_runtime::html! { <Text id="shell-activity-feed">Activity feed</Text> }),
            (events.as_str(), foundation_ui_runtime::html! { <Text id="shell-events-feed">Events feed</Text> }),
        ],
    );
    let changes = state.shell_changes.to_string();
    foundation_ui_runtime::html! { <Stack>{workspace}<Text id="shell-changes">{changes}</Text></Stack> }
}

fn status_bar<const SERVER: bool>(state: &State, ctx: &Ctx, detail: bool) -> Html {
    let bar = StatusBar::new("status-bar-sample").render(
        state
            .status_start
            .then(|| foundation_ui_runtime::html! { <Text id="status-bar-line">Line 5</Text> }),
        Some(foundation_ui_runtime::html! { <Text id="status-bar-document">Saved</Text> }),
        state.status_end.then(
            || foundation_ui_runtime::html! { <Text id="status-bar-language">English</Text> },
        ),
    );
    let start = detail.then(|| {
        b::<SERVER>(
            "StatusBar",
            "start",
            foundation_i18n::text!(ctx, "Toggle start"),
        )
    });
    let end = b::<SERVER>(
        "StatusBar",
        "end",
        foundation_i18n::text!(ctx, "Toggle end"),
    );
    foundation_ui_runtime::html! { <Stack spacing="8">{bar}<Stack axis="horizontal" spacing="8">{start}{end}</Stack></Stack> }
}

fn welcome<const SERVER: bool>(state: &State, ctx: &Ctx, detail: bool) -> Html {
    let open = b::<SERVER>(
        "Welcome",
        "open",
        foundation_i18n::text!(ctx, "Open Welcome"),
    );
    let doc = state.welcome_open.then(|| {
        let lines = if detail { 12 } else { 2 };
        let paragraphs = (1..=lines)
            .map(|line| {
                let id = format!("welcome-paragraph-{line}");
                let text = foundation_i18n::text!(
                    ctx,
                    "Step {line}. Choose a workspace and keep the selected view.",
                    line = line
                );
                foundation_ui_runtime::html! { <Text id={id}>{text}</Text> }
            })
            .collect::<Vec<_>>();
        let reading = Welcome::new("welcome-sample", "welcome-scroll")
            .render(foundation_ui_runtime::html! { <Stack spacing="8">{paragraphs}</Stack> });
        foundation_ui_runtime::html! { <Stack height="160">{reading}</Stack> }
    });
    foundation_ui_runtime::html! { <Stack spacing="8">{open}{doc}</Stack> }
}

fn reveal<const SERVER: bool>(state: &State, detail: bool) -> Html {
    let length = if detail { state.fields.len() } else { 3 };
    let fields = state
        .fields
        .iter()
        .take(length)
        .enumerate()
        .map(|(i, value)| {
            let number = i + 1;
            let label = format!("Field {number}");
            let input = TextInput::new(format!("reveal-tab-focus-field-{number}"), label.clone())
                .with_change(gesture_action::<SERVER>());
            let input = if SERVER {
                input.with_action_state()
            } else {
                input
            };
            let mut input =
                sample_actions::with_class(input.render(value.clone()), "explorer-reveal-field");
            input.attributes.push(("placeholder".into(), label.into()));
            input
        })
        .collect();
    let demo = RevealTabFocus::new("reveal-tab-focus-scroll").render(fields);
    let height = if detail { "230" } else { "108" };
    foundation_ui_runtime::html! { <Stack class="explorer-reveal-sample" height={height}>{demo}</Stack> }
}

fn checked_input(value: &str) -> Result<bool, ErrorTrace<ActionError>> {
    match value {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(input_error("Use a checked or unchecked navigation choice")),
    }
}

fn apply_gesture<const SERVER: bool, S>(
    ctx: &Context,
    token: &str,
    event: &Interaction<S>,
    mobile: bool,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |doc, _| {
        if let Ok(site) = Site::for_panel(doc, "Sidebar") {
            if event.event_name == "change" && site.owns(doc, "sidebar-project-name", event) {
                let draft = doc
                    .panel_state
                    .navigation
                    .sidebar
                    .draft
                    .as_mut()
                    .ok_or_else(|| input_error("Open the project prompt"))?;
                let was_empty = draft.trim().is_empty();
                draft.clone_from(&event.input_value);
                if was_empty == draft.trim().is_empty() {
                    return Ok(());
                }
                // A disabled button has no action. Replace it when the name becomes valid or empty.
                return crate::stories::explorer::catalog::replace_sample_target::<SERVER>(
                    ctx,
                    doc,
                    "Sidebar",
                    site,
                    "sidebar-create",
                );
            }
            if matches!(event.event_name.as_str(), "tap" | "click") {
                let (context, key) = event
                    .input_value
                    .strip_prefix("context:")
                    .map_or((false, event.input_value.as_str()), |key| (true, key));
                if let Some(route) = [
                    "playground",
                    "history",
                    "genesis",
                    "introduction",
                    "general",
                ]
                .into_iter()
                .find(|&route| {
                    route == key && site.owns(doc, &sample_actions::name("Sidebar", route), event)
                }) {
                    let sidebar = &mut doc.panel_state.navigation.sidebar;
                    if context {
                        sidebar.context = Some(route);
                    } else if mobile {
                        sidebar.change_mobile(route)?;
                    } else {
                        sidebar.change(route)?;
                    }
                    return site.replace::<SERVER>(ctx, doc, "Sidebar");
                }
            }
        }
        apply_navigation_field::<SERVER, _>(ctx, doc, event)
    })?
}

struct LocalGesture;
struct ServerGesture;
#[foundation_ui_runtime::view_defaults(name = "change_explorer_navigation_gesture")]
impl RenderPlatform for LocalGesture {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        apply_gesture::<false, _>(ctx, "", &event, false)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named mobile update immediately"
    )]
    async fn mobile(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        apply_gesture::<false, _>(ctx, "", &event, true)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named desktop update immediately"
    )]
    async fn desktop(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        apply_gesture::<false, _>(ctx, "", &event, false)
    }
}
impl RenderPlatform for ServerGesture {
    type State = String;
    type Input = String;
    const NAME: &'static str = "change_explorer_navigation_gesture";
    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        apply_gesture::<true, _>(ctx, &event.state, &event, false)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named mobile update immediately"
    )]
    async fn mobile(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        apply_gesture::<true, _>(ctx, &event.state, &event, true)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named desktop update immediately"
    )]
    async fn desktop(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        apply_gesture::<true, _>(ctx, &event.state, &event, false)
    }
}

fn gesture_action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerGesture, String>()
    } else {
        typed_action_reference::<LocalGesture, String>()
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    sample_actions::register::<SERVER, Navigation>(actions)?;
    status_bar_gallery::register::<SERVER>(actions)?;
    welcome_gallery::register::<SERVER>(actions)?;
    shell_gallery::register::<SERVER>(actions)?;
    if SERVER {
        actions.register(ServerGesture)
    } else {
        actions.register(LocalGesture)
    }
}

pub(super) const PANELS: &[Panel] = &[
    Panel::new(
        "Accordion",
        |ctx| foundation_i18n::text!(ctx, "Accordion"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "The accordion uses collapse internally to make it collapsible."
            )
        },
        "",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Breadcrumb",
        |ctx| foundation_i18n::text!(ctx, "Breadcrumb"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "A breadcrumb navigation element that shows the current location in a hierarchy."
            )
        },
        "",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Collapsible",
        |ctx| foundation_i18n::text!(ctx, "Collapsible"),
        |ctx| foundation_i18n::text!(ctx, "An interactive element that expands/collapses."),
        "",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Dock",
        |ctx| foundation_i18n::text!(ctx, "Dock"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Drag tabs between groups or towards an edge to split the workspace."
            )
        },
        "",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "GridLayout",
        |ctx| foundation_i18n::text!(ctx, "GridLayout"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "A grid whose items can be dragged and resized into place."
            )
        },
        "",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "GroupBox",
        |ctx| foundation_i18n::text!(ctx, "GroupBox"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "A styled container element that with an optional title to groups related content together."
            )
        },
        "",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Resizable",
        |ctx| foundation_i18n::text!(ctx, "Resizable"),
        |ctx| foundation_i18n::text!(ctx, "The resizable panels."),
        "",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Separator",
        |ctx| foundation_i18n::text!(ctx, "Separator"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "A separator that can be either vertical or horizontal."
            )
        },
        "",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Shell",
        |ctx| foundation_i18n::text!(ctx, "Shell"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Run a ticking JavaScript quote board beside a Rust one, sharing state through a native module."
            )
        },
        "",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Sidebar",
        |ctx| foundation_i18n::text!(ctx, "Sidebar"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Find a nested route and keep it selected when the sidebar closes."
            )
        },
        "",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "StatusBar",
        |ctx| foundation_i18n::text!(ctx, "StatusBar"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "A horizontal bar with left/center/right regions, usually placed at the bottom."
            )
        },
        "",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Welcome",
        |ctx| foundation_i18n::text!(ctx, "Welcome"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "UI components for building fantastic desktop application by using GPUI."
            )
        },
        "",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "RevealTabFocus",
        |ctx| foundation_i18n::text!(ctx, "Reveal Tab Focus"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Scroll areas keep the focused control in view during keyboard navigation."
            )
        },
        "",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
];

fn apply_c1_navigation_field<const SERVER: bool, S>(
    ctx: &Context,
    doc: &mut Document,
    event: &Interaction<S>,
) -> Option<ActionResult> {
    let mut owned = None;
    for key in ["GridLayout", "GroupBox", "Resizable", "Dock"] {
        let Ok(site) = Site::for_panel(doc, key) else {
            continue;
        };
        let found: Option<String> = match key {
            "GridLayout" => grid_layout::Gallery::owned_controls()
                .iter()
                .find(|&&source| site.owns(doc, source, event))
                .map(|&s| s.to_owned()),
            "GroupBox" => group_box::Gallery::owned_controls()
                .iter()
                .find(|&&source| site.owns(doc, source, event))
                .map(|&s| s.to_owned()),
            "Resizable" => resizable::Gallery::owned_dividers()
                .iter()
                .find(|&&source| site.owns(doc, source, event))
                .map(|&s| s.to_owned()),
            "Dock" => [
                "dock-divider-left",
                "dock-divider-right",
                "dock-divider-bottom",
                "dock-divider-center",
                "dock-tab-explorer",
                "dock-tab-search",
                "dock-tab-editor",
                "dock-tab-preview",
                "dock-tab-outline",
                "dock-tab-terminal",
                "dock-tab-problems",
                "dock-group-left",
                "dock-group-right",
                "dock-group-bottom",
                "dock-group-editor",
                "dock-group-preview",
                "dock-group-split-1",
                "dock-group-split-2",
                "dock-group-split-3",
                "dock-group-split-4",
            ]
            .into_iter()
            .find(|&source| dock::Gallery::owns_source(source) && site.owns(doc, source, event))
            .map(str::to_owned),
            _ => None,
        };
        if let Some(source) = found {
            owned = Some((site, key, source));
            break;
        }
    }
    let (site, key, source) = owned?;
    let state = &mut doc.panel_state.navigation;
    let res = match key {
        "Dock" => state
            .dock
            .apply_gesture(&source, &event.event_name, &event.input_value),
        "GridLayout" => {
            if source == "grid-dash-canvas" || source == "grid-handle-canvas" {
                state.grid_layout.apply_canvas(&source, &event.input_value)
            } else {
                checked_input(&event.input_value)
                    .and_then(|v| state.grid_layout.set_switch(&source, v))
            }
        }
        "GroupBox" => {
            checked_input(&event.input_value).and_then(|v| state.group_box.set_toggle(&source, v))
        }
        "Resizable" => event
            .input_value
            .parse::<u32>()
            .map_err(|_| input_error("Use an integer pane width"))
            .and_then(|w| state.resizable.resize_divider(&source, w)),
        _ => Err(input_error("Use the navigation control's named action")),
    };
    Some(res.and_then(|()| site.replace::<SERVER>(ctx, doc, key)))
}

fn apply_navigation_field<const SERVER: bool, S>(
    ctx: &Context,
    doc: &mut Document,
    event: &Interaction<S>,
) -> ActionResult {
    if let Some(result) = apply_c1_navigation_field::<SERVER, S>(ctx, doc, event) {
        return result;
    }

    let candidates = [
        ("Sidebar", "sidebar-notifications"),
        ("Sidebar", "sidebar-models-notifications"),
        ("Sidebar", "sidebar-documentation-notifications"),
        ("Sidebar", "sidebar-settings-notifications"),
        ("Accordion", "accordion-switch"),
        ("Accordion", "accordion-checkbox"),
        ("Collapsible", "collapsible-push"),
        ("Collapsible", "collapsible-email"),
        ("Collapsible", "collapsible-sms"),
    ];
    let owned = candidates.iter().find_map(|&(key, source)| {
        let site = Site::for_panel(doc, key).ok()?;
        site.owns(doc, source, event).then_some((site, key, source))
    });
    if let Some((site, key, source)) = owned {
        let state = &mut doc.panel_state.navigation;
        match (source, event.event_name.as_str()) {
            (
                "sidebar-notifications"
                | "sidebar-models-notifications"
                | "sidebar-documentation-notifications"
                | "sidebar-settings-notifications",
                "change",
            ) => {
                state.sidebar.notifications = checked_input(&event.input_value)?;
            }
            ("accordion-switch" | "accordion-checkbox", "change") => {
                state
                    .accordion
                    .set_control(source, checked_input(&event.input_value)?)?;
            }
            ("collapsible-push" | "collapsible-email" | "collapsible-sms", "change") => state
                .disclosures
                .set(source, checked_input(&event.input_value)?)?,
            _ => return Err(input_error("Use the navigation control's named action")),
        }
        return site.replace::<SERVER>(ctx, doc, key);
    }
    let site = Site::for_panel(doc, "RevealTabFocus")?;
    if event.event_name == "change" {
        if let Some(index) =
            (0..14).find(|i| site.owns(doc, &format!("reveal-tab-focus-field-{}", i + 1), event))
        {
            doc.panel_state.navigation.fields[index].clone_from(&event.input_value);
            return site.replace::<SERVER>(ctx, doc, "RevealTabFocus");
        }
    }
    Err(input_error("Use a mounted navigation gesture"))
}
