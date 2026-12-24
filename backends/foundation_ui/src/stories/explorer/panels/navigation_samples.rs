//! Demonstrate desktop workspace controls with independent named state.

mod accordion;
mod disclosure;

use std::num::NonZeroUsize;

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use crate::{
    components::{
        dock::{DockEdge, DockGroup, DockLayout},
        menus::{Menu, MenuCommand, MenuEntry},
        navigation::{
            Breadcrumb, BreadcrumbItem, Collapsible, DockRegion, GridCell, GridLayout, GridTile,
            GroupBox, NavigationTab, Resizable, RevealTabFocus, Separator, SeparatorAxis, Shell,
            Sidebar, SidebarEntry, SidebarGroup, SidebarMode, StatusBar, Tabs, Welcome,
        },
        Button, Switch, Tab, TextInput,
    },
    shared::ui_base::SwitchState,
};
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{
        template_types::{Html, HtmlText},
        typed_action_reference, RenderPlatform,
    },
};
use foundation_ui_wire::MountSurface;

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
    dock: DockLayout,
    dock_bottom: &'static str,
    grid: GridLayout,
    grid_single: bool,
    grid_editing: bool,
    grid_last: &'static str,
    email_notices: bool,
    summaries: bool,
    pane_width: u32,
    separator_result: &'static str,
    shell_feed: &'static str,
    shell_changes: usize,
    sidebar: SidebarState,
    status_start: bool,
    status_end: bool,
    welcome_open: bool,
    fields: [String; 14],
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
            dock: dock_layout(),
            dock_bottom: "terminal",
            grid: grid_layout(),
            grid_single: false,
            grid_editing: false,
            grid_last: "Ready",
            email_notices: false,
            summaries: true,
            pane_width: 220,
            separator_result: "Choose an action",
            shell_feed: "activity",
            shell_changes: 0,
            sidebar: SidebarState::default(),
            status_start: true,
            status_end: true,
            welcome_open: false,
            fields: Default::default(),
        }
    }
}

fn dock_layout() -> DockLayout {
    DockLayout::new([
        DockGroup::new("side", ["explorer", "search"], "explorer")
            .expect("Available Explorer group"),
        DockGroup::new("editor", ["document"], "document").expect("Available editor group"),
        DockGroup::new("bottom", ["terminal", "problems"], "terminal")
            .expect("Available bottom group"),
    ])
    .expect("Distinct dock groups")
}

fn grid_layout() -> GridLayout {
    GridLayout::new("grid-layout-content", NonZeroUsize::new(2).unwrap())
        .with_placements([
            GridTile::new("activity", GridCell::new(0, 0)),
            GridTile::new("status", GridCell::new(1, 0)),
        ])
        .expect("Distinct dashboard tiles")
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
            ("Dock", "bottom") => {
                let open = state.dock.group("bottom").is_some_and(DockGroup::is_open);
                state.dock.set_open("bottom", !open);
            }
            ("Dock", "terminal") => state.dock_bottom = "terminal",
            ("Dock", "problems") => state.dock_bottom = "problems",
            ("Dock", "reset") => {
                state.dock = dock_layout();
                state.dock_bottom = "terminal";
            }
            ("GridLayout", "columns") => state.grid_single = !state.grid_single,
            ("GridLayout", "edit") => {
                state.grid_editing = !state.grid_editing;
                state.grid.set_editing(state.grid_editing);
            }
            ("GridLayout", "reset") => {
                state.grid = grid_layout();
                state.grid_single = false;
                state.grid_editing = false;
                state.grid_last = "Ready";
            }
            ("GridLayout", "activity") => state.grid_last = "Selected activity",
            ("GridLayout", "status") => state.grid_last = "Selected status",
            ("GroupBox", "reset") => {
                state.email_notices = false;
                state.summaries = true;
            }
            ("Resizable", "compact") => state.pane_width = 140,
            ("Resizable", "reset") => state.pane_width = 220,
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
    let demo = match key {
        "Accordion" => return state.accordion.render::<SERVER>(detail, surface),
        "Breadcrumb" if detail => {
            return breadcrumb_gallery::<SERVER>(state, ctx, doc.locale().direction() == "rtl")
        }
        "Breadcrumb" => breadcrumb_preview::<SERVER>(state, ctx, doc.locale().direction() == "rtl"),
        "Collapsible" if detail && surface == MountSurface::Native => {
            return state.disclosures.render::<SERVER>()
        }
        "Collapsible" => collapsible::<SERVER>(state, ctx),
        "Dock" => dock::<SERVER>(state, ctx, detail),
        "GridLayout" => grid::<SERVER>(state, ctx, detail),
        "GroupBox" => group_box::<SERVER>(state, ctx, detail),
        "Resizable" => resizable::<SERVER>(state, ctx),
        "Separator" => separator::<SERVER>(state, ctx, detail),
        "Shell" => shell::<SERVER>(state),
        "Sidebar" => sidebar::<SERVER>(state, ctx, detail),
        "StatusBar" => status_bar::<SERVER>(state, ctx, detail),
        "Welcome" => welcome::<SERVER>(state, ctx, detail),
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

fn gesture_button<const SERVER: bool>(name: &'static str, label: &'static str) -> Button {
    let button = Button::new(name, label, gesture_action::<SERVER>());
    if SERVER {
        button.with_action_state()
    } else {
        button
    }
}

fn dock<const SERVER: bool>(state: &State, ctx: &Ctx, detail: bool) -> Html {
    let moved = state.dock.split_at("split").is_some();
    let section = if moved {
        "Explorer moved to Editor"
    } else {
        "Explorer and Search"
    };
    let explorer = (!moved).then(|| {
        state.dock.panel_handle(
            "explorer",
            gesture_button::<SERVER>("dock-explorer", "Explorer"),
        )
    });
    let target = (!moved).then(|| {
        state.dock.split_target(
            "editor",
            "explorer",
            gesture_button::<SERVER>("dock-split-target", "Move Explorer to editor edge"),
        )
    });
    let split = moved.then(
        || foundation_ui_runtime::html! { <Stack id="dock-split"><Text>Explorer</Text></Stack> },
    );
    let bottom = detail.then(|| {
        let mut region = DockRegion::new(
            "dock-bottom-region", Tabs::new("dock-bottom-tabs", sample_actions::value("Dock", state.dock_bottom)),
            button::<SERVER>("Dock", "bottom", foundation_i18n::text!(ctx, "Bottom dock")),
        );
        region.set_open(state.dock.group("bottom").is_some_and(DockGroup::is_open));
        region.render(&[tab::<SERVER>("Dock", "terminal", "Terminal"), tab::<SERVER>("Dock", "problems", "Problems")], &[
            (sample_actions::value("Dock", "terminal").as_str(), foundation_ui_runtime::html! { <Text id="dock-terminal-pane">Terminal ready</Text> }),
            (sample_actions::value("Dock", "problems").as_str(), foundation_ui_runtime::html! { <Text id="dock-problems-pane">No problems</Text> }),
        ])
    });
    foundation_ui_runtime::html! {
        <Stack spacing="8"><Text id="dock-result">{section}</Text><Stack axis="horizontal" spacing="12">{explorer}{target}{split}</Stack>{bottom}</Stack>
    }
}

fn grid<const SERVER: bool>(state: &State, ctx: &Ctx, detail: bool) -> Html {
    let columns = if state.grid_single { 1 } else { 2 };
    let activity = state.grid.tile_handle(
        "activity",
        gesture_button::<SERVER>("grid-layout-activity", "Activity"),
    );
    let status = state.grid.tile_handle(
        "status",
        gesture_button::<SERVER>("grid-layout-status", "Status"),
    );
    let moved = state.grid.placement("activity") == Some(GridCell::new(1, 1));
    let tiles = if moved {
        vec![status, activity]
    } else {
        vec![activity, status]
    };
    let grid =
        GridLayout::new("grid-layout-grid", NonZeroUsize::new(columns).unwrap()).render(tiles);
    let edit = b::<SERVER>(
        "GridLayout",
        "edit",
        foundation_i18n::text!(ctx, "Toggle editing"),
    );
    let reflow = b::<SERVER>(
        "GridLayout",
        "columns",
        foundation_i18n::text!(ctx, "Toggle one column"),
    );
    let target = detail.then(|| {
        state.grid.cell_target(
            GridCell::new(1, 1),
            gesture_button::<SERVER>("grid-layout-target", "Move activity tile")
                .with_value("activity"),
        )
    });
    let occupied = detail.then(|| {
        state.grid.cell_target(
            GridCell::new(1, 0),
            gesture_button::<SERVER>("grid-layout-occupied", "Occupied cell"),
        )
    });
    let result = state.grid_last;
    foundation_ui_runtime::html! {
        <Stack spacing="8">{grid}<Text id="grid-layout-result">{result}</Text>
            <Stack axis="horizontal" class="explorer-wrapping-row" spacing="8">{edit}{reflow}{target}{occupied}</Stack>
        </Stack>
    }
}

fn group_box<const SERVER: bool>(state: &State, ctx: &Ctx, detail: bool) -> Html {
    let title = foundation_i18n::text!(ctx, "Email notifications");
    let filled = GroupBox::new("group-box-email", Some(title.into()))
        .with_style("group-box explorer-group-filled")
        .render(
            vec![toggle::<SERVER>(
                "group-box-notices",
                "New messages",
                state.email_notices,
            )],
            None,
        );
    let outlined = detail.then(|| {
        GroupBox::new("group-box-untitled", None)
            .with_style("group-box explorer-group-outlined")
            .render(
                vec![toggle::<SERVER>(
                    "group-box-summaries",
                    "Weekly summaries",
                    state.summaries,
                )],
                None,
            )
    });
    foundation_ui_runtime::html! { <Stack spacing="8">{filled}{outlined}</Stack> }
}

fn resizable<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let panes = Resizable::new(
        "resizable-sample",
        "resizable-left",
        120..=320,
        state.pane_width,
    )
    .expect("A bounded sample pane")
    .with_fixed_pane()
    .with_divider(
        "resizable-divider",
        "Resize left pane",
        gesture_action::<SERVER>(),
    )
    .render(
        foundation_ui_runtime::html! { <Text>Files</Text> },
        foundation_ui_runtime::html! { <Text>Editor</Text> },
        false,
    );
    let compact = b::<SERVER>(
        "Resizable",
        "compact",
        foundation_i18n::text!(ctx, "Compact left"),
    );
    let width = state.pane_width.to_string();
    foundation_ui_runtime::html! { <Stack spacing="8">{panes}<Text id="resizable-width">{width}</Text>{compact}</Stack> }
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

const COMPANIES: &[(&str, &str)] = &[
    ("twitter", "Twitter Inc."),
    ("meta", "Meta Platforms"),
    ("google", "Google Inc."),
];

struct Branch {
    key: &'static str,
    title: &'static str,
    children: &'static [(&'static str, &'static str)],
}

const PLATFORM: &[Branch] = &[
    Branch {
        key: "playground",
        title: "Playground",
        children: &[
            ("history", "History"),
            ("starred", "Starred"),
            ("playground-settings", "Settings"),
        ],
    },
    Branch {
        key: "models",
        title: "Models",
        children: &[
            ("genesis", "Genesis"),
            ("explorer", "Explorer"),
            ("quantum", "Quantum"),
        ],
    },
    Branch {
        key: "documentation",
        title: "Documentation",
        children: &[
            ("introduction", "Introduction"),
            ("get-started", "Get Started"),
            ("tutorial", "Tutorial"),
            ("changelog", "Changelog"),
        ],
    },
    Branch {
        key: "settings",
        title: "Settings",
        children: &[
            ("general", "General"),
            ("team", "Team"),
            ("billing", "Billing"),
            ("limits", "Limits"),
        ],
    },
];

const DESIGN: Branch = Branch {
    key: "design",
    title: "Design Engineering",
    children: &[("child-a", "Child A"), ("child-b", "Child B")],
};
const RESEARCH: Branch = Branch {
    key: "research",
    title: "Research project",
    children: &[("notes", "Research notes")],
};

#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "The example has independent controls"
)]
struct SidebarState {
    route: String,
    mode: SidebarMode,
    collapsed: bool,
    right: bool,
    click_open: bool,
    dynamic: bool,
    notifications: bool,
    company: &'static str,
    companies_open: bool,
    projects: Vec<String>,
    draft: Option<String>,
    open: std::collections::BTreeSet<&'static str>,
    context: Option<&'static str>,
}

impl Default for SidebarState {
    fn default() -> Self {
        Self {
            route: "home".into(),
            mode: SidebarMode::Compact,
            collapsed: false,
            right: false,
            click_open: false,
            dynamic: false,
            notifications: false,
            company: "Company Name",
            companies_open: false,
            projects: Vec::new(),
            draft: None,
            open: ["playground", "research"].into(),
            context: None,
        }
    }
}

impl SidebarState {
    fn branch(key: &str) -> Option<&'static Branch> {
        PLATFORM.iter().chain([&DESIGN, &RESEARCH]).find(|branch| {
            branch.key == key || branch.children.iter().any(|&(child, _)| child == key)
        })
    }

    fn title(&self, key: &str) -> Option<&str> {
        match key {
            "home" => Some("Home"),
            "sales" => Some("Sales and Marketing"),
            "travel" => Some("Travel"),
            _ => {
                if let Some(branch) = Self::branch(key) {
                    if branch.key == key {
                        return Some(branch.title);
                    }
                    return branch
                        .children
                        .iter()
                        .find(|(child, _)| *child == key)
                        .map(|(_, title)| *title);
                }
                let index = key.strip_prefix("created-")?.parse::<usize>().ok()?;
                self.projects.get(index).map(String::as_str)
            }
        }
    }

    fn change(&mut self, command: &str) -> Result<(), ErrorTrace<ActionError>> {
        self.context = None;
        match command {
            "reset" => *self = Self::default(),
            "toggle" if self.mode != SidebarMode::Fixed => self.collapsed = !self.collapsed,
            "mode" => self.mode = SidebarMode::Offcanvas,
            "icon" => self.mode = SidebarMode::Compact,
            "fixed" => {
                self.mode = SidebarMode::Fixed;
                self.collapsed = false;
            }
            "right" => self.right = !self.right,
            "click-open" => self.click_open = !self.click_open,
            "dynamic" => {
                self.dynamic = !self.dynamic;
                if self.dynamic {
                    self.open.insert("design");
                } else {
                    self.open.remove("design");
                    if matches!(self.route.as_str(), "child-a" | "child-b") {
                        self.route = "design".into();
                    }
                }
            }
            "company" => self.companies_open = !self.companies_open,
            "new-project" => self.draft = Some(String::new()),
            "cancel" => self.draft = None,
            "create" => {
                let name = self
                    .draft
                    .as_deref()
                    .map(str::trim)
                    .filter(|name| !name.is_empty())
                    .ok_or_else(|| input_error("Enter a project name"))?;
                self.route = format!("created-{}", self.projects.len());
                self.projects.push(name.to_owned());
                self.draft = None;
            }
            "dismiss" => {}
            "root" => self.route = "home".into(),
            "parent" => {
                self.route = Self::branch(&self.route)
                    .ok_or_else(|| input_error("Select a nested route"))?
                    .key
                    .into();
            }
            _ => {
                if let Some((_, title)) = COMPANIES.iter().find(|(id, _)| *id == command) {
                    self.company = title;
                    self.companies_open = false;
                } else if let Some(key) = command.strip_prefix("expand-") {
                    let branch =
                        Self::branch(key).ok_or_else(|| input_error("Choose a sidebar group"))?;
                    if !self.open.remove(branch.key) {
                        self.open.insert(branch.key);
                    }
                } else if self.title(command).is_some() && !matches!(command, "quantum" | "travel")
                {
                    if let Some(branch) = Self::branch(command) {
                        if self.click_open || command != branch.key {
                            self.open.insert(branch.key);
                        }
                    }
                    command.clone_into(&mut self.route);
                } else {
                    return Err(input_error("Choose an available sidebar route"));
                }
            }
        }
        Ok(())
    }
}
fn sidebar_activity() -> Html {
    let cards = [
        ("projects", "Active projects", "12", "+2 this week"),
        ("members", "Team members", "28", "4 online"),
        ("completed", "Tasks completed", "84%", "+6% this month"),
    ]
    .into_iter()
    .map(|(key, title, value, detail)| {
        let name = format!("sidebar-summary-{key}");
        foundation_ui_runtime::html! {
            <Stack class="explorer-group-filled" spacing="4">
                <Text>{title}</Text><Text id={name}>{value}</Text><Text>{detail}</Text>
            </Stack>
        }
    })
    .collect::<Vec<_>>();
    let rows = [
        ("review", "Design review completed", "12 minutes ago"),
        ("brief", "Project brief updated", "1 hour ago"),
        ("joined", "Maya joined the workspace", "3 hours ago"),
    ]
    .into_iter()
    .map(|(key, title, time)| {
        let name = format!("sidebar-summary-{key}");
        foundation_ui_runtime::html! {
            <Stack spacing="4"><Text id={name}>{title}</Text><Text>{time}</Text></Stack>
        }
    })
    .collect::<Vec<_>>();
    foundation_ui_runtime::html! {
        <Stack id="sidebar-content" spacing="12">
            {cards}<Text>Recent activity</Text><Text>Today</Text>{rows}
        </Stack>
    }
}

fn sidebar_company<const SERVER: bool>(state: &SidebarState) -> Html {
    let entries = COMPANIES
        .iter()
        .map(|&(key, label)| {
            let command = MenuCommand::new(
                sample_actions::name("Sidebar", key),
                label,
                sample_actions::action::<SERVER, Navigation>(),
                sample_actions::value("Sidebar", key),
            )
            .with_checked(state.company == label);
            MenuEntry::Command(if SERVER {
                command.with_action_state()
            } else {
                command
            })
        })
        .collect();
    let trigger = button::<SERVER>("Sidebar", "company", state.company);
    let company =
        Menu::new("sidebar-companies", "Company", trigger, entries).render(state.companies_open);
    foundation_ui_runtime::html! { <Stack id="sidebar-header">{company}<Text>Enterprise</Text></Stack> }
}

fn sidebar_project<const SERVER: bool>(state: &SidebarState) -> Html {
    let Some(draft) = &state.draft else {
        return b::<SERVER>("Sidebar", "new-project", "New project");
    };
    let input = TextInput::new("sidebar-project-name", "Project name")
        .with_change(gesture_action::<SERVER>());
    let field = if SERVER {
        input.with_action_state()
    } else {
        input
    }
    .render(draft.clone());
    let create = button::<SERVER>("Sidebar", "create", "Create").render(!draft.trim().is_empty());
    let cancel = b::<SERVER>("Sidebar", "cancel", "Cancel");
    foundation_ui_runtime::html! {
        <Stack spacing="4"><Text>Project name</Text>{field}{create}{cancel}</Stack>
    }
}
fn sidebar_path<const SERVER: bool>(state: &SidebarState) -> Html {
    let mut path = Vec::new();
    if state.route != "home" {
        path.push(BreadcrumbItem::Route(
            button::<SERVER>("Sidebar", "root", "Home"),
            true,
        ));
    }
    if let Some(branch) =
        SidebarState::branch(&state.route).filter(|branch| branch.key != state.route)
    {
        path.push(BreadcrumbItem::Route(
            button::<SERVER>("Sidebar", "parent", branch.title),
            true,
        ));
    }
    let label = state.title(&state.route).expect("Selected sidebar route");
    path.push(BreadcrumbItem::Location(
        "sidebar-current".into(),
        label.to_owned().into(),
    ));
    Breadcrumb::new("sidebar-path", false).render(&path)
}

fn context_route<const SERVER: bool>(state: &SidebarState, key: &str, label: &'static str) -> Html {
    let button = Button::new(
        sample_actions::name("Sidebar", key),
        label,
        gesture_action::<SERVER>(),
    )
    .with_value(key.to_owned())
    .with_utility_classes("context-trigger")
    .with_selected(state.route == key);
    let button = if SERVER {
        button.with_action_state()
    } else {
        button
    };
    button.render(true)
}

fn sidebar_branch<const SERVER: bool>(state: &SidebarState, branch: &Branch) -> SidebarEntry {
    let key = branch.key;
    let compact = state.collapsed && state.mode == SidebarMode::Compact;
    let open = state.open.contains(key);
    if key == "design" && !state.dynamic {
        return sidebar_route::<SERVER>(key, branch.title);
    }
    let mut entries = Vec::new();
    if compact {
        entries.push(sidebar_route::<SERVER>(key, branch.title));
    }
    let parent = if key == "playground" {
        context_route::<SERVER>(state, key, branch.title)
    } else {
        button::<SERVER>("Sidebar", key, branch.title)
            .with_selected(state.route == key)
            .render(true)
    };
    let label = if open {
        format!("Hide {}", branch.title)
    } else {
        format!("Show {}", branch.title)
    };
    let caret = button::<SERVER>("Sidebar", &format!("expand-{key}"), label)
        .with_utility_classes("disclosure-trigger")
        .with_selected(open)
        .render(true);
    let mut first = None;
    let mut switch = None;
    if open {
        for (index, &(child, title)) in branch.children.iter().enumerate() {
            if !compact && index == 0 && key != "design" {
                first = Some(context_route::<SERVER>(state, child, title));
                let (name, label) = match key {
                    "playground" => ("sidebar-notifications", "Notifications"),
                    "models" => ("sidebar-models-notifications", "Model notifications"),
                    "documentation" => (
                        "sidebar-documentation-notifications",
                        "Documentation notifications",
                    ),
                    _ => ("sidebar-settings-notifications", "Settings notifications"),
                };
                switch = Some(toggle::<SERVER>(name, label, state.notifications));
            } else {
                entries.push(sidebar_route::<SERVER>(child, title));
            }
        }
    }
    let header =
        foundation_ui_runtime::html! { <Stack spacing="4">{parent}{caret}{first}{switch}</Stack> };
    let group = SidebarGroup::new(format!("sidebar-group-{key}"), branch.title, entries)
        .with_header(header);
    let group = if let Some(item) = state
        .context
        .filter(|item| *item == key || branch.children[0].0 == *item)
    {
        let caption = if item == "playground" {
            "About"
        } else {
            "This is a label"
        };
        let dismiss = b::<SERVER>("Sidebar", "dismiss", "Dismiss");
        group.with_footer(foundation_ui_runtime::html! {
            <Stack><Text id="sidebar-context-item">{caption}</Text>{dismiss}</Stack>
        })
    } else {
        group
    };
    SidebarEntry::Group(group)
}

fn sidebar<const SERVER: bool>(state: &State, ctx: &Ctx, detail: bool) -> Html {
    let state = &state.sidebar;
    let sidebar = Sidebar::new(
        "sidebar-sample",
        state.mode,
        button::<SERVER>(
            "Sidebar",
            "toggle",
            foundation_i18n::text!(ctx, "Toggle sidebar"),
        ),
    );
    let mut entries = vec![sidebar_route::<SERVER>("home", "Home")];
    let research = SidebarGroup::new(
        "sidebar-project",
        "Research project",
        vec![sidebar_route::<SERVER>("notes", "Research notes")],
    );
    entries.push(SidebarEntry::Group(SidebarGroup::new(
        "sidebar-projects",
        "Projects",
        vec![SidebarEntry::Group(research)],
    )));
    if detail {
        entries.extend(
            PLATFORM
                .iter()
                .map(|branch| sidebar_branch::<SERVER>(state, branch)),
        );
        entries.push(sidebar_branch::<SERVER>(state, &DESIGN));
        entries.push(sidebar_route::<SERVER>("sales", "Sales and Marketing"));
        entries.push(sidebar_route::<SERVER>("travel", "Travel"));
        for (index, label) in state.projects.iter().enumerate() {
            entries.push(sidebar_route::<SERVER>(&format!("created-{index}"), label));
        }
    } else if !matches!(state.route.as_str(), "home" | "notes") {
        entries.push(sidebar_route::<SERVER>(
            &state.route,
            state.title(&state.route).expect("Selected sidebar route"),
        ));
    }
    let header = detail.then(|| sidebar_company::<SERVER>(state));
    let footer = detail.then(|| {
        let prompt = sidebar_project::<SERVER>(state);
        foundation_ui_runtime::html! { <Stack id="sidebar-footer" spacing="8">{prompt}<Text>Jason Lee</Text></Stack> }
    });
    let rail = sidebar.render_grouped(
        state.collapsed,
        &sample_actions::value("Sidebar", &state.route),
        &entries,
        header,
        footer,
    );
    let path = sidebar_path::<SERVER>(state);
    if !detail {
        return foundation_ui_runtime::html! { <Stack spacing="8">{path}{rail}</Stack> };
    }
    let options = [
        ("icon", "Icon mode", state.mode == SidebarMode::Compact),
        (
            "mode",
            "Offcanvas mode",
            state.mode == SidebarMode::Offcanvas,
        ),
        ("fixed", "Fixed mode", state.mode == SidebarMode::Fixed),
        ("right", "Right side", state.right),
        ("click-open", "Click to open", state.click_open),
        ("dynamic", "Dynamic children", state.dynamic),
    ]
    .into_iter()
    .map(|(key, label, selected)| {
        button::<SERVER>("Sidebar", key, label)
            .with_selected(selected)
            .render(true)
    })
    .collect::<Vec<_>>();
    let width = if state.collapsed { "64" } else { "240" };
    let rail = foundation_ui_runtime::html! { <Stack width={width}>{rail}</Stack> };
    let content = sidebar_activity();
    let (left, right) = if state.right {
        (content, rail)
    } else {
        (rail, content)
    };
    foundation_ui_runtime::html! {
        <Stack spacing="8">
            <Stack axis="horizontal" class="explorer-wrapping-row" spacing="6">{options}</Stack>
            {path}
            <Stack axis="horizontal" align="start" spacing="12">{left}{right}</Stack>
        </Stack>
    }
}

fn sidebar_route<const SERVER: bool>(key: &str, label: &str) -> SidebarEntry {
    SidebarEntry::Route(
        tab::<SERVER>("Sidebar", key, label.to_owned())
            .with_enabled(!matches!(key, "quantum" | "travel")),
    )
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
            if event.event_name == "tap" {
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
        apply_gesture::<false, _>(ctx, "", &event)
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
        apply_gesture::<true, _>(ctx, &event.state, &event)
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
        "workspace-return",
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
        "workspace-return",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Collapsible",
        |ctx| foundation_i18n::text!(ctx, "Collapsible"),
        |ctx| foundation_i18n::text!(ctx, "An interactive element that expands/collapses."),
        "workspace-return",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Dock",
        |ctx| foundation_i18n::text!(ctx, "Dock"),
        |ctx| foundation_i18n::text!(ctx, "Move Explorer to a split and reopen the bottom dock."),
        "workspace-return",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "GridLayout",
        |ctx| foundation_i18n::text!(ctx, "GridLayout"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Move tiles and keep their names through a column change."
            )
        },
        "workspace-narrow",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "GroupBox",
        |ctx| foundation_i18n::text!(ctx, "GroupBox"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Read named settings inside titled and untitled groups."
            )
        },
        "workspace-return",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Resizable",
        |ctx| foundation_i18n::text!(ctx, "Resizable"),
        |ctx| foundation_i18n::text!(ctx, "Resize the left pane within its bounds."),
        "workspace-narrow",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Separator",
        |ctx| foundation_i18n::text!(ctx, "Separator"),
        |ctx| foundation_i18n::text!(ctx, "Separate two named commands with a readable label."),
        "workspace-return",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Shell",
        |ctx| foundation_i18n::text!(ctx, "Shell"),
        |ctx| foundation_i18n::text!(ctx, "Select one feed and keep one active workspace panel."),
        "workspace-return",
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
        "workspace-return",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "StatusBar",
        |ctx| foundation_i18n::text!(ctx, "StatusBar"),
        |ctx| foundation_i18n::text!(ctx, "Align workspace status as its end regions change."),
        "workspace-narrow",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Welcome",
        |ctx| foundation_i18n::text!(ctx, "Welcome"),
        |ctx| foundation_i18n::text!(ctx, "Open the introduction and select its scrollable text."),
        "workspace-return",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "RevealTabFocus",
        |ctx| foundation_i18n::text!(ctx, "RevealTabFocus"),
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "Keep each named field visible during keyboard traversal."
            )
        },
        "workspace-narrow",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
];

fn apply_navigation_field<const SERVER: bool, S>(
    ctx: &Context,
    doc: &mut Document,
    event: &Interaction<S>,
) -> ActionResult {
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
        ("Dock", "dock-split-target"),
        ("Dock", "dock-explorer"),
        ("GridLayout", "grid-layout-target"),
        ("GridLayout", "grid-layout-activity"),
        ("GridLayout", "grid-layout-status"),
        ("GroupBox", "group-box-notices"),
        ("GroupBox", "group-box-summaries"),
        ("Resizable", "resizable-divider"),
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
                checked_input(&event.input_value)?;
            }
            ("collapsible-push" | "collapsible-email" | "collapsible-sms", "change") => state
                .disclosures
                .set(source, checked_input(&event.input_value)?)?,
            ("dock-split-target", "tap") => {
                state
                    .dock
                    .move_to_split(&event.input_value, "editor", "split", DockEdge::Right);
            }
            ("dock-explorer", "tap") => return Ok(()),
            ("grid-layout-target", "tap") => {
                if state
                    .grid
                    .move_tile(&event.input_value, GridCell::new(1, 1))
                {
                    state.grid_last = "Tile moved";
                }
            }
            ("grid-layout-activity", "tap") => state.grid_last = "Selected activity",
            ("grid-layout-status", "tap") => state.grid_last = "Selected status",
            ("group-box-notices", "change") => {
                state.email_notices = checked_input(&event.input_value)?;
            }
            ("group-box-summaries", "change") => {
                state.summaries = checked_input(&event.input_value)?;
            }
            ("resizable-divider", "change") => {
                let width = event
                    .input_value
                    .parse::<u32>()
                    .map_err(|_| input_error("Use an integer pane width"))?;
                state.pane_width = width.clamp(120, 320);
            }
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
            return Ok(());
        }
    }
    Err(input_error("Use a mounted navigation gesture"))
}
