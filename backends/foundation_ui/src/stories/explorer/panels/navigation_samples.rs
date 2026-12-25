//! Demonstrate desktop workspace controls with independent named state.

mod accordion;
mod disclosure;
mod dock;
mod grid_layout;
mod group_box;
mod resizable;
mod reveal_tab_focus_gallery;
mod separator_gallery;
mod shell_gallery;
mod status_bar_gallery;
mod welcome_gallery;

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use crate::{
    components::{
        menus::{Menu, MenuCommand, MenuEntry},
        navigation::{
            Breadcrumb, BreadcrumbItem, Collapsible, NavigationTab, RevealTabFocus, Separator,
            SeparatorAxis, Shell, Sidebar, SidebarEntry, SidebarGroup, SidebarMode, StatusBar,
            Tabs, Welcome,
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
    dock: dock::Gallery,
    grid_layout: grid_layout::Gallery,
    group_box: group_box::Gallery,
    resizable: resizable::Gallery,
    separator_result: &'static str,
    shell_feed: &'static str,
    shell_changes: usize,
    sidebar: SidebarState,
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
            sidebar: SidebarState::default(),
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
        "Dock" if detail => return state.dock.render::<SERVER>(true),
        "Dock" => state.dock.render::<SERVER>(false),
        "GridLayout" if detail => return state.grid_layout.render::<SERVER>(true),
        "GridLayout" => state.grid_layout.render::<SERVER>(false),
        "GroupBox" if detail => return state.group_box.render::<SERVER>(true),
        "GroupBox" => state.group_box.render::<SERVER>(false),
        "Resizable" if detail => return state.resizable.render::<SERVER>(true),
        "Resizable" => state.resizable.render::<SERVER>(false),
        "Separator" if detail => return separator_gallery::render_detail(),
        "Separator" => separator::<SERVER>(state, ctx, detail),
        "Shell" if detail => return state.shell_gallery.render::<SERVER>(),
        "Shell" => shell::<SERVER>(state),
        "Sidebar" => sidebar::<SERVER>(state, ctx, detail),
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

fn gesture_button<const SERVER: bool>(
    name: impl Into<std::borrow::Cow<'static, str>>,
    label: impl Into<HtmlText>,
) -> Button {
    let button = Button::new(name, label, gesture_action::<SERVER>());
    if SERVER {
        button.with_action_state()
    } else {
        button
    }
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
        |ctx| foundation_i18n::text!(ctx, "Drag tabs between groups or towards an edge to split the workspace."),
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
                "A grid whose items can be dragged and resized into place."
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
                "A styled container element that with an optional title to groups related content together."
            )
        },
        "workspace-return",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Resizable",
        |ctx| foundation_i18n::text!(ctx, "Resizable"),
        |ctx| foundation_i18n::text!(ctx, "The resizable panels."),
        "workspace-narrow",
        Category::Navigation,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Separator",
        |ctx| foundation_i18n::text!(ctx, "Separator"),
        |ctx| {
            foundation_i18n::text!(ctx, "A separator that can be either vertical or horizontal.")
        },
        "workspace-return",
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
        |ctx| {
            foundation_i18n::text!(
                ctx,
                "A horizontal bar with left/center/right regions, usually placed at the bottom."
            )
        },
        "workspace-narrow",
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
        "workspace-return",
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
        "workspace-narrow",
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
                checked_input(&event.input_value)?;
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
