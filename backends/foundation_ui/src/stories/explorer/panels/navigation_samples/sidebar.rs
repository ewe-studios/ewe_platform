//! Render the `Sidebar` Kit parity workspace and its compact catalog preview.

use std::collections::BTreeSet;

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{action::ActionError, view::template_types::Html};
use foundation_ui_wire::Platform;

use super::{b, button, gesture_action, sample_actions, Navigation};
use crate::{
    components::{
        menus::{Menu, MenuCommand, MenuEntry, MenuPopupPlacement},
        navigation::{
            Breadcrumb, BreadcrumbItem, NavigationTab, Separator, SeparatorAxis, Sidebar,
            SidebarEntry, SidebarGroup, SidebarMode, SidebarSide,
        },
        overlays::{Tooltip, TooltipPlacement},
        visuals::{Badge, BadgeColor, BadgeContent, DrawingCommand, DrawingMark, Icon},
        Button, Switch, SwitchColor, SwitchSize, Tab, TextInput,
    },
    shared::ui_base::SwitchState,
    stories::explorer::document::input_error,
};

const COMPANIES: &[(&str, &str)] = &[
    ("twitter", "Twitter Inc."),
    ("meta", "Meta Platforms"),
    ("google", "Google Inc."),
];

pub(super) struct Branch {
    pub(super) key: &'static str,
    pub(super) title: &'static str,
    pub(super) children: &'static [(&'static str, &'static str)],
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
    reason = "The example stores independent sidebar mode flags"
)]
pub(super) struct SidebarState {
    route: String,
    mode: SidebarMode,
    collapsed: bool,
    right: bool,
    click_open: bool,
    dynamic: bool,
    pub(super) notifications: bool,
    company: &'static str,
    companies_open: bool,
    options_open: bool,
    projects: Vec<String>,
    pub(super) draft: Option<String>,
    open: BTreeSet<&'static str>,
    pub(super) context: Option<&'static str>,
}

impl Default for SidebarState {
    fn default() -> Self {
        Self {
            route: "playground".into(),
            mode: SidebarMode::Compact,
            collapsed: false,
            right: false,
            click_open: false,
            dynamic: false,
            notifications: false,
            company: "Company Name",
            companies_open: false,
            options_open: false,
            projects: Vec::new(),
            draft: None,
            open: ["playground"].into(),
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

    pub(super) fn change(&mut self, command: &str) -> Result<(), ErrorTrace<ActionError>> {
        self.context = None;
        match command {
            "reset" => *self = Self::default(),
            "close" => {
                self.options_open = false;
                self.companies_open = false;
                self.collapsed = true;
            }
            "toggle" if self.mode != SidebarMode::Fixed => {
                self.options_open = false;
                self.companies_open = false;
                self.collapsed = !self.collapsed;
            }
            "options" => {
                self.companies_open = false;
                self.options_open = !self.options_open;
            }
            "mode" => {
                self.mode = SidebarMode::Offcanvas;
                self.options_open = false;
            }
            "icon" => {
                self.mode = SidebarMode::Compact;
                self.options_open = false;
            }
            "fixed" => {
                self.mode = SidebarMode::Fixed;
                self.collapsed = false;
                self.options_open = false;
            }
            "right" => {
                self.right = !self.right;
                self.options_open = false;
            }
            "click-open" => {
                self.click_open = !self.click_open;
                self.options_open = false;
            }
            "dynamic" => {
                self.dynamic = !self.dynamic;
                self.options_open = false;
                if self.dynamic {
                    self.open.insert("design");
                } else {
                    self.open.remove("design");
                    if matches!(self.route.as_str(), "child-a" | "child-b") {
                        self.route = "design".into();
                    }
                }
            }
            "company" => {
                self.options_open = false;
                self.companies_open = !self.companies_open;
            }
            "new-project" => {
                self.options_open = false;
                self.companies_open = false;
                self.draft = Some(String::new());
            }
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
            _ => self.change_target(command)?,
        }
        Ok(())
    }

    fn change_target(&mut self, command: &str) -> Result<(), ErrorTrace<ActionError>> {
        if let Some((_, title)) = COMPANIES.iter().find(|(id, _)| *id == command) {
            self.company = title;
            self.companies_open = false;
        } else if let Some(key) = command.strip_prefix("expand-") {
            let branch = Self::branch(key).ok_or_else(|| input_error("Choose a sidebar group"))?;
            if !self.open.remove(branch.key) {
                self.open.insert(branch.key);
            }
        } else if self.title(command).is_some() && !matches!(command, "quantum" | "travel") {
            if let Some(branch) = Self::branch(command) {
                if self.click_open || command != branch.key {
                    self.open.insert(branch.key);
                }
            }
            self.options_open = false;
            self.companies_open = false;
            command.clone_into(&mut self.route);
        } else {
            return Err(input_error("Choose an available sidebar route"));
        }
        Ok(())
    }

    pub(super) fn change_mobile(&mut self, command: &str) -> Result<(), ErrorTrace<ActionError>> {
        match command {
            "close" => {
                self.context = None;
                self.options_open = false;
                self.companies_open = false;
                self.collapsed = true;
                Ok(())
            }
            "toggle" => {
                self.context = None;
                self.options_open = false;
                self.companies_open = false;
                self.collapsed = !self.collapsed;
                Ok(())
            }
            "create" => {
                self.change("create")?;
                self.collapsed = true;
                Ok(())
            }
            "reset" | "options" | "mode" | "icon" | "fixed" | "right" | "click-open"
            | "dynamic" | "company" | "new-project" | "cancel" | "dismiss" | "root" | "parent" => {
                self.change(command)
            }
            _ if COMPANIES.iter().any(|(id, _)| *id == command)
                || command.starts_with("expand-") =>
            {
                self.change(command)
            }
            _ => {
                self.change(command)?;
                self.collapsed = true;
                Ok(())
            }
        }
    }
}

pub(super) fn render_for_platform<const SERVER: bool>(
    state: &SidebarState,
    ctx: &Ctx,
    platform: Platform,
) -> Html {
    match platform {
        Platform::Android | Platform::Ios => render_mobile::<SERVER>(state, ctx),
        _ => render::<SERVER>(state, ctx, true),
    }
}

fn render_mobile<const SERVER: bool>(state: &SidebarState, ctx: &Ctx) -> Html {
    let side = if state.right {
        SidebarSide::Right
    } else {
        SidebarSide::Left
    };
    let toggle_btn = button::<SERVER>(
        "Sidebar",
        "toggle",
        foundation_i18n::text!(ctx, "Toggle sidebar"),
    )
    .with_utility_classes("kit-sidebar-toggle-btn selected-face");
    let close_btn = button::<SERVER>(
        "Sidebar",
        "close",
        foundation_i18n::text!(ctx, "Close sidebar"),
    )
    .as_cancel()
    .with_utility_classes("kit-sidebar-drawer-close selected-face");

    let sidebar = Sidebar::new("sidebar-sample", state.mode, toggle_btn)
        .with_side(side)
        .with_body_classes("kit-sidebar-body")
        .with_drawer_close(close_btn)
        .with_drawer_classes("kit-sidebar-mobile-drawer")
        .with_drawer_label(foundation_i18n::text!(ctx, "Sidebar navigation"));

    let hamburger = sidebar.render_mobile_toggle(!state.collapsed);
    let route_title = state.title(&state.route).unwrap_or("Playground").to_owned();
    let options_menu = render_options_menu::<SERVER>(state);
    let topbar = foundation_ui_runtime::html! {
        <Stack class="kit-sidebar-mobile-topbar" axis="horizontal" align="center" spacing="10">
            {hamburger}
            <Text id="sidebar-current" class="kit-sidebar-page-title">{route_title}</Text>
            <Stack class="kit-sidebar-grow"/>
            {options_menu}
        </Stack>
    };
    let activity = sidebar_activity_for_axis("vertical");
    let mobile_page = foundation_ui_runtime::html! {
        <Stack class="kit-sidebar-mobile-main" spacing="14">
            {topbar}
            <Text class="kit-sidebar-page-subtitle">A quick view of your workspace activity.</Text>
            {activity}
        </Stack>
    };

    let entries = build_entries::<SERVER>(state, true);
    let mut workspace = sidebar.render_mobile_drawer(
        !state.collapsed,
        &sample_actions::value("Sidebar", &state.route),
        &entries,
        Some(sidebar_company::<SERVER>(state)),
        Some(sidebar_footer::<SERVER>(state)),
        mobile_page,
    );
    style_sidebar_routes(&mut workspace, false);

    let reset = b::<SERVER>("Sidebar", "reset", foundation_i18n::text!(ctx, "Reset"));
    foundation_ui_runtime::html! {
        <Stack id="sidebar-demo" class="kit-sidebar-mobile-page" spacing="0">
            {workspace}
            <Stack axis="horizontal" hidden="true">{reset}</Stack>
        </Stack>
    }
}

pub(super) fn render<const SERVER: bool>(state: &SidebarState, ctx: &Ctx, detail: bool) -> Html {
    let sidebar = Sidebar::new(
        "sidebar-sample",
        state.mode,
        button::<SERVER>(
            "Sidebar",
            "toggle",
            foundation_i18n::text!(ctx, "Toggle sidebar"),
        ),
    );
    let entries = build_entries::<SERVER>(state, detail);
    let header = detail.then(|| sidebar_company::<SERVER>(state));
    let footer = detail.then(|| sidebar_footer::<SERVER>(state));

    if !detail {
        let mut rail = sidebar.render_grouped(
            state.collapsed,
            &sample_actions::value("Sidebar", &state.route),
            &entries,
            header,
            footer,
        );
        style_sidebar_routes(
            &mut rail,
            state.collapsed && state.mode == SidebarMode::Compact,
        );
        let path = sidebar_path::<SERVER>(state, detail);
        return foundation_ui_runtime::html! { <Stack spacing="8">{path}{rail}</Stack> };
    }

    let side = if state.right {
        SidebarSide::Right
    } else {
        SidebarSide::Left
    };
    let detail_sidebar = sidebar
        .with_side(side)
        .with_external_toggle()
        .with_body_classes("kit-sidebar-body")
        .with_compact_header(sidebar_company_compact())
        .with_compact_footer(sidebar_footer_compact())
        .with_compact_tooltips();
    let mut rail = detail_sidebar.render_grouped(
        state.collapsed,
        &sample_actions::value("Sidebar", &state.route),
        &entries,
        header,
        footer,
    );
    let compact = state.collapsed && state.mode == SidebarMode::Compact;
    style_sidebar_routes(&mut rail, compact);
    let rail_class = match (state.right, compact) {
        (true, true) => "kit-sidebar-rail kit-sidebar-rail-right kit-sidebar-rail-compact",
        (true, false) => "kit-sidebar-rail kit-sidebar-rail-right",
        (false, true) => "kit-sidebar-rail kit-sidebar-rail-left kit-sidebar-rail-compact",
        (false, false) => "kit-sidebar-rail kit-sidebar-rail-left",
    };
    sample_actions::add_classes(&mut rail, rail_class);
    let rail_wrap = if state.collapsed && state.mode == SidebarMode::Offcanvas {
        foundation_ui_runtime::html! { <Stack width="0">{rail}</Stack> }
    } else {
        let width = if state.collapsed { "48" } else { "220" };
        foundation_ui_runtime::html! { <Stack class="kit-sidebar-rail-wrap" width={width}>{rail}</Stack> }
    };

    let main = render_main::<SERVER>(state, ctx);
    let (left, right) = if state.right {
        (main, rail_wrap)
    } else {
        (rail_wrap, main)
    };
    let reset = b::<SERVER>("Sidebar", "reset", foundation_i18n::text!(ctx, "Reset"));
    foundation_ui_runtime::html! {
        <Stack id="sidebar-demo" class="kit-sidebar-page" spacing="0">
            <Stack id="sidebar-shell" class="kit-sidebar-shell" axis="horizontal" spacing="0">
                {left}{right}
            </Stack>
            <Stack axis="horizontal" hidden="true">{reset}</Stack>
        </Stack>
    }
}

fn build_entries<const SERVER: bool>(state: &SidebarState, detail: bool) -> Vec<SidebarEntry> {
    if !detail {
        let research = SidebarGroup::new(
            "sidebar-project",
            "Research project",
            vec![sidebar_route::<SERVER>(
                "notes",
                "Research notes",
                None,
                false,
            )],
        );
        let mut entries = vec![
            sidebar_route::<SERVER>("home", "Home", None, false),
            SidebarEntry::Group(SidebarGroup::new(
                "sidebar-projects",
                "Projects",
                vec![SidebarEntry::Group(research)],
            )),
        ];
        if !matches!(state.route.as_str(), "home" | "notes") {
            entries.push(sidebar_route::<SERVER>(
                &state.route,
                state.title(&state.route).expect("Selected sidebar route"),
                None,
                false,
            ));
        }
        return entries;
    }

    let platform_children: Vec<SidebarEntry> = PLATFORM
        .iter()
        .map(|branch| sidebar_branch::<SERVER>(state, branch))
        .collect();
    let platform_group = SidebarGroup::new("sidebar-group-platform", "Platform", platform_children)
        .with_header(foundation_ui_runtime::html! {
            <Text class="kit-sidebar-group-label">Platform</Text>
        });

    let mut project_entries = vec![
        sidebar_branch::<SERVER>(state, &DESIGN),
        sales_route::<SERVER>(state),
        sidebar_route::<SERVER>(
            "travel",
            "Travel",
            Some("/explorer-media/map.svg"),
            state.route == "travel",
        ),
    ];
    for (index, label) in state.projects.iter().enumerate() {
        let key = format!("created-{index}");
        project_entries.push(sidebar_route::<SERVER>(
            &key,
            label,
            None,
            state.route == key,
        ));
    }

    let plus_icon = Button::icon_asset(
        "sidebar-new-project-icon",
        "/explorer-media/plus.svg",
        14,
        "icon-tint kit-sidebar-muted-icon",
    );
    let plus_btn = button::<SERVER>("Sidebar", "new-project", "New project")
        .with_utility_classes("kit-sidebar-icon-btn selected-face")
        .render_with_content(plus_icon, true);
    let plus_tip = Tooltip::new("sidebar-new-project-tooltip", "New Project")
        .with_desktop_trigger()
        .with_placement(TooltipPlacement::TopCenter)
        .render(Some(plus_btn));
    let projects_header = foundation_ui_runtime::html! {
        <Stack class="kit-sidebar-group-head" axis="horizontal" align="center" spacing="4">
            <Text class="kit-sidebar-group-label">Projects</Text>
            <Stack class="kit-sidebar-grow"/>
            {plus_tip}
        </Stack>
    };
    let projects_group = SidebarGroup::new("sidebar-projects", "Projects", project_entries)
        .with_header(projects_header);

    vec![
        SidebarEntry::Group(platform_group),
        SidebarEntry::Group(projects_group),
    ]
}

fn render_main<const SERVER: bool>(state: &SidebarState, ctx: &Ctx) -> Html {
    let toggle_btn = (state.mode != SidebarMode::Fixed).then(|| {
        let asset = match (state.right, state.collapsed) {
            (false, false) => "/explorer-media/panel-left.svg",
            (false, true) => "/explorer-media/panel-left-open.svg",
            (true, false) => "/explorer-media/panel-right.svg",
            (true, true) => "/explorer-media/panel-right-open.svg",
        };
        let icon = Button::icon_asset(
            "sidebar-toggle-icon",
            asset,
            15,
            "icon-tint kit-sidebar-icon",
        );
        button::<SERVER>(
            "Sidebar",
            "toggle",
            foundation_i18n::text!(ctx, "Toggle sidebar"),
        )
        .with_selected(!state.collapsed)
        .with_utility_classes("kit-sidebar-toggle-btn selected-face")
        .render_with_content(icon, true)
    });
    let sep = (state.mode != SidebarMode::Fixed).then(|| {
        Separator::new("sidebar-topbar-sep", SeparatorAxis::Vertical, false)
            .with_utility_classes("kit-sidebar-vsep")
            .render(None)
    });
    let path = sidebar_path::<SERVER>(state, true);
    let topbar_class = if state.right && state.mode != SidebarMode::Fixed {
        "kit-sidebar-topbar kit-sidebar-topbar-right"
    } else {
        "kit-sidebar-topbar"
    };
    let topbar = if state.right && state.mode != SidebarMode::Fixed {
        foundation_ui_runtime::html! {
            <Stack class={topbar_class} axis="horizontal" align="center" spacing="12">
                {path}
                <Stack axis="horizontal" align="center" spacing="10">{sep}{toggle_btn}</Stack>
            </Stack>
        }
    } else {
        foundation_ui_runtime::html! {
            <Stack class={topbar_class} axis="horizontal" align="center" spacing="10">
                {toggle_btn}{sep}{path}
            </Stack>
        }
    };

    let route_title = SidebarState::branch(&state.route)
        .map(|branch| branch.title)
        .or_else(|| state.title(&state.route))
        .unwrap_or("Playground")
        .to_owned();
    let options_menu = render_options_menu::<SERVER>(state);
    let header_row = foundation_ui_runtime::html! {
        <Stack class="kit-sidebar-header-row" axis="horizontal" align="start" spacing="16">
            <Stack class="kit-sidebar-heading-copy" spacing="4">
                <Text class="kit-sidebar-page-title">{route_title}</Text>
                <Text class="kit-sidebar-page-subtitle">A quick view of your workspace activity.</Text>
            </Stack>
            <Stack class="kit-sidebar-grow"/>
            {options_menu}
        </Stack>
    };
    let activity = sidebar_activity();

    foundation_ui_runtime::html! {
        <Stack class="kit-sidebar-main" spacing="16">
            {topbar}
            {header_row}
            {activity}
        </Stack>
    }
}

fn render_options_menu<const SERVER: bool>(state: &SidebarState) -> Html {
    let entries = vec![
        option_entry::<SERVER>("icon", "Icon mode", state.mode == SidebarMode::Compact),
        option_entry::<SERVER>(
            "mode",
            "Offcanvas mode",
            state.mode == SidebarMode::Offcanvas,
        ),
        option_entry::<SERVER>("fixed", "Fixed mode", state.mode == SidebarMode::Fixed),
        MenuEntry::Separator,
        option_entry::<SERVER>("right", "Right Side", state.right),
        option_entry::<SERVER>("click-open", "Click to Open", state.click_open),
        option_entry::<SERVER>("dynamic", "Dynamic Children", state.dynamic),
    ];
    Menu::new(
        "sidebar-options-wrap",
        "Options",
        button::<SERVER>("Sidebar", "options", "Options")
            .with_utility_classes("kit-sidebar-options-btn selected-face"),
        entries,
    )
    .with_container_spacing("0")
    .with_popup_id("sidebar-options-menu")
    .with_popup_anchor("sidebar-options")
    .with_popup_placement(MenuPopupPlacement::Dropdown)
    .with_popup_classes("kit-sidebar-options-menu")
    .with_separator_prefix("sidebar-opt-sep")
    .render(state.options_open)
}

fn option_entry<const SERVER: bool>(command: &str, label: &str, checked: bool) -> MenuEntry {
    let item = MenuCommand::new(
        sample_actions::name("Sidebar", command),
        label.to_owned(),
        sample_actions::action::<SERVER, Navigation>(),
        sample_actions::value("Sidebar", command),
    )
    .with_checked(checked)
    .with_utility_classes("kit-sidebar-menu-row selected-face");
    MenuEntry::Command(if SERVER {
        item.with_action_state()
    } else {
        item
    })
}

fn sidebar_activity() -> Html {
    sidebar_activity_for_axis("horizontal")
}

fn sidebar_activity_for_axis(cards_axis: &'static str) -> Html {
    let cards: Vec<Html> = [
        ("projects", "Active projects", "12", "+2 this week"),
        ("members", "Team members", "28", "4 online"),
        ("completed", "Tasks completed", "84%", "+6% this month"),
    ]
    .into_iter()
    .map(|(key, title, value, detail)| {
        let name = format!("sidebar-summary-{key}");
        foundation_ui_runtime::html! {
            <Stack class="kit-sidebar-card" spacing="8">
                <Text class="kit-sidebar-card-label">{title}</Text>
                <Text id={name} class="kit-sidebar-card-value">{value}</Text>
                <Text class="kit-sidebar-card-detail">{detail}</Text>
            </Stack>
        }
    })
    .collect();

    let rows: Vec<Html> = [
        (
            "review",
            "/explorer-media/circle-check.svg",
            "Design review completed",
            "12 minutes ago",
        ),
        (
            "brief",
            "/explorer-media/file.svg",
            "Project brief updated",
            "1 hour ago",
        ),
        (
            "joined",
            "/explorer-media/circle-user.svg",
            "Maya joined the workspace",
            "3 hours ago",
        ),
    ]
    .into_iter()
    .map(|(key, asset, title, time)| {
        let name = format!("sidebar-summary-{key}");
        let icon = Button::icon_asset(
            format!("sidebar-activity-{key}-icon"),
            asset,
            15,
            "icon-tint kit-sidebar-icon",
        );
        foundation_ui_runtime::html! {
            <Stack class="kit-sidebar-activity-row" axis="horizontal" align="center" spacing="12">
                <Stack class="kit-sidebar-activity-avatar" align="center">{icon}</Stack>
                <Stack class="kit-sidebar-activity-copy" spacing="2">
                    <Text id={name} class="kit-sidebar-activity-title">{title}</Text>
                    <Text class="kit-sidebar-activity-time">{time}</Text>
                </Stack>
            </Stack>
        }
    })
    .collect();

    let sep = Separator::new("sidebar-activity-sep", SeparatorAxis::Horizontal, false)
        .with_utility_classes("kit-sidebar-hsep")
        .render(None);

    foundation_ui_runtime::html! {
        <Stack id="sidebar-content" class="kit-sidebar-content" spacing="16">
            <Stack class="kit-sidebar-cards" axis={cards_axis} spacing="12">{cards}</Stack>
            <Stack class="kit-sidebar-activity-card" spacing="0">
                <Stack class="kit-sidebar-activity-head" axis="horizontal" align="center" spacing="8">
                    <Text class="kit-sidebar-activity-heading">Recent activity</Text>
                    <Stack class="kit-sidebar-grow"/>
                    <Text class="kit-sidebar-activity-today">Today</Text>
                </Stack>
                {sep}
                {rows}
            </Stack>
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
            .with_checked(state.company == label)
            .with_utility_classes("kit-sidebar-menu-row selected-face");
            MenuEntry::Command(if SERVER {
                command.with_action_state()
            } else {
                command
            })
        })
        .collect();
    let brand_icon = gallery_vertical_end_icon("sidebar-brand-icon");
    let chevron = Button::icon_asset(
        "sidebar-company-chevrons",
        "/explorer-media/chevrons-up-down.svg",
        14,
        "icon-tint kit-sidebar-muted-icon",
    );
    let trigger_face = foundation_ui_runtime::html! {
        <Stack class="kit-sidebar-company-face" axis="horizontal" align="center" spacing="8">
            <Stack class="kit-sidebar-brand-tile" align="center">{brand_icon}</Stack>
            <Stack class="kit-sidebar-brand-copy" spacing="0">
                <Text class="kit-sidebar-brand-title">{state.company}</Text>
                <Text class="kit-sidebar-brand-sub">Enterprise</Text>
            </Stack>
            <Stack class="kit-sidebar-grow"/>
            {chevron}
        </Stack>
    };
    let trigger = button::<SERVER>("Sidebar", "company", state.company)
        .with_utility_classes("kit-sidebar-company-btn selected-face");
    let company = Menu::new("sidebar-companies", "Company", trigger, entries)
        .with_container_spacing("0")
        .with_trigger_content(trigger_face)
        .with_popup_id("sidebar-companies-menu")
        .with_popup_anchor("sidebar-company")
        .with_popup_placement(MenuPopupPlacement::Dropdown)
        .with_popup_classes("kit-sidebar-company-menu")
        .render(state.companies_open);
    foundation_ui_runtime::html! {
        <Stack id="sidebar-header" class="kit-sidebar-header">{company}</Stack>
    }
}

fn sidebar_company_compact() -> Html {
    let brand_icon = gallery_vertical_end_compact_icon("sidebar-brand-compact-icon");
    foundation_ui_runtime::html! {
        <Stack id="sidebar-header-compact" class="kit-sidebar-compact-header" align="center">
            {brand_icon}
        </Stack>
    }
}

fn sidebar_footer<const SERVER: bool>(state: &SidebarState) -> Html {
    let prompt = state.draft.as_ref().map(|draft| {
        let input = TextInput::new("sidebar-project-name", "Project name")
            .with_change(gesture_action::<SERVER>());
        let field = if SERVER {
            input.with_action_state()
        } else {
            input
        }
        .render(draft.clone());
        let create = button::<SERVER>("Sidebar", "create", "Create")
            .with_utility_classes("kit-sidebar-prompt-btn selected-face")
            .render(!draft.trim().is_empty());
        let cancel = button::<SERVER>("Sidebar", "cancel", "Cancel")
            .with_utility_classes("kit-sidebar-prompt-btn selected-face")
            .render(true);
        foundation_ui_runtime::html! {
            <Stack class="kit-sidebar-prompt" spacing="4">
                <Text class="kit-sidebar-card-detail">Project name</Text>
                {field}
                <Stack axis="horizontal" spacing="6">{create}{cancel}</Stack>
            </Stack>
        }
    });
    let user_icon = Button::icon_asset(
        "sidebar-user-icon",
        "/explorer-media/circle-user.svg",
        16,
        "icon-tint kit-sidebar-icon",
    );
    let chevrons = Button::icon_asset(
        "sidebar-user-chevrons",
        "/explorer-media/chevrons-up-down.svg",
        14,
        "icon-tint kit-sidebar-muted-icon",
    );
    foundation_ui_runtime::html! {
        <Stack id="sidebar-footer" class="kit-sidebar-footer" spacing="6">
            {prompt}
            <Stack class="kit-sidebar-user-row" axis="horizontal" align="center" spacing="8">
                {user_icon}
                <Text class="kit-sidebar-user-name">Jason Lee</Text>
                <Stack class="kit-sidebar-grow"/>
                {chevrons}
            </Stack>
        </Stack>
    }
}

fn sidebar_footer_compact() -> Html {
    let user_icon = Button::icon_asset(
        "sidebar-user-compact-icon",
        "/explorer-media/circle-user.svg",
        16,
        "icon-tint kit-sidebar-icon",
    );
    foundation_ui_runtime::html! {
        <Stack id="sidebar-footer-compact" class="kit-sidebar-compact-footer" align="center">
            {user_icon}
        </Stack>
    }
}

fn sidebar_path<const SERVER: bool>(state: &SidebarState, detail: bool) -> Html {
    let mut path = Vec::new();
    if detail {
        path.push(BreadcrumbItem::Location(
            "sidebar-breadcrumb-root".into(),
            "Breadcrumb".into(),
        ));
    }
    if state.route != "home" {
        path.push(BreadcrumbItem::Route(
            button::<SERVER>("Sidebar", "root", "Home")
                .with_utility_classes("kit-sidebar-crumb selected-face"),
            true,
        ));
    }
    if let Some(branch) =
        SidebarState::branch(&state.route).filter(|branch| branch.key != state.route)
    {
        path.push(BreadcrumbItem::Route(
            button::<SERVER>("Sidebar", "parent", branch.title)
                .with_utility_classes("kit-sidebar-crumb selected-face"),
            true,
        ));
    }
    let label = state.title(&state.route).expect("Selected sidebar route");
    path.push(BreadcrumbItem::Location(
        "sidebar-current".into(),
        label.to_owned().into(),
    ));
    let mut bc = Breadcrumb::new("sidebar-path", false);
    if detail {
        bc = bc.with_chevrons(
            "/explorer-media/chevron-left.svg",
            "/explorer-media/chevron-right.svg",
        );
    }
    bc.render(&path)
}

fn branch_icon(key: &str) -> Option<&'static str> {
    match key {
        "playground" => Some("/explorer-media/square-terminal.svg"),
        "models" => Some("/explorer-media/bot.svg"),
        "documentation" => Some("/explorer-media/book-open.svg"),
        "settings" => Some("/explorer-media/settings-2.svg"),
        "design" => Some("/explorer-media/frame.svg"),
        _ => None,
    }
}

fn context_route<const SERVER: bool>(
    state: &SidebarState,
    key: &str,
    label: &'static str,
    icon_asset: Option<&'static str>,
    danger: bool,
    sub_item: bool,
) -> Html {
    let selected = state.route == key;
    let base_cls = if sub_item {
        "kit-sidebar-sub-btn context-trigger selected-face"
    } else {
        "kit-sidebar-row-btn-in-branch context-trigger selected-face"
    };
    let classes = if selected && sub_item {
        format!("{base_cls} kit-sidebar-row-active")
    } else {
        base_cls.to_owned()
    };
    let label_class = if danger {
        "kit-sidebar-danger-text"
    } else {
        "kit-sidebar-row-label"
    };
    let icon = icon_asset.map(|asset| {
        Button::icon_asset(
            format!("sidebar-{key}-icon"),
            asset,
            15,
            "icon-tint kit-sidebar-icon",
        )
    });
    let face = foundation_ui_runtime::html! {
        <Stack class="kit-sidebar-row-face" axis="horizontal" align="center" spacing="8">
            {icon}
            <Text class={label_class}>{label}</Text>
        </Stack>
    };
    let button = Button::new(
        sample_actions::name("Sidebar", key),
        label,
        gesture_action::<SERVER>(),
    )
    .with_value(key.to_owned())
    .with_utility_classes(classes)
    .with_selected(selected);
    let button = if SERVER {
        button.with_action_state()
    } else {
        button
    };
    button.render_with_content(face, true)
}

#[allow(clippy::too_many_lines)]
fn sidebar_branch<const SERVER: bool>(state: &SidebarState, branch: &Branch) -> SidebarEntry {
    let key = branch.key;
    let compact = state.collapsed && state.mode == SidebarMode::Compact;
    let open = state.open.contains(key);
    let icon_asset = branch_icon(key);

    if key == "design" && !state.dynamic {
        let bell = Button::icon_asset(
            "sidebar-design-bell",
            "/explorer-media/bell.svg",
            14,
            "icon-tint kit-sidebar-muted-icon",
        );
        let badge = Badge::new("sidebar-design-badge", "Notifications")
            .with_color(BadgeColor::Red)
            .render(bell, BadgeContent::Dot);
        let badge_wrap = foundation_ui_runtime::html! {
            <Stack class="kit-sidebar-badge-wrap" align="center">{badge}</Stack>
        };
        return sidebar_route_with_suffix::<SERVER>(
            key,
            branch.title,
            icon_asset,
            Some(badge_wrap),
            state.route == key,
        );
    }

    let mut entries = Vec::new();
    if compact {
        entries.push(sidebar_route::<SERVER>(
            key,
            branch.title,
            icon_asset,
            state.route == key,
        ));
    }

    let selected_parent = state.route == key;
    let parent = if key == "playground" {
        context_route::<SERVER>(state, key, branch.title, icon_asset, false, false)
    } else {
        let icon = icon_asset.map(|asset| {
            Button::icon_asset(
                format!("sidebar-{key}-icon"),
                asset,
                15,
                "icon-tint kit-sidebar-icon",
            )
        });
        let trailing_badge = (key == "design").then(|| {
            let bell = Button::icon_asset(
                "sidebar-design-bell",
                "/explorer-media/bell.svg",
                14,
                "icon-tint kit-sidebar-muted-icon",
            );
            Badge::new("sidebar-design-badge", "Notifications")
                .with_color(BadgeColor::Red)
                .render(bell, BadgeContent::Dot)
        });
        let face = foundation_ui_runtime::html! {
            <Stack class="kit-sidebar-row-face" axis="horizontal" align="center" spacing="6">
                {icon}
                <Text class="kit-sidebar-row-label">{branch.title}</Text>
                <Stack class="kit-sidebar-grow"/>
                {trailing_badge}
            </Stack>
        };
        button::<SERVER>("Sidebar", key, branch.title)
            .with_selected(selected_parent)
            .with_utility_classes("kit-sidebar-row-btn-in-branch selected-face")
            .render_with_content(face, true)
    };

    let caret_label = if open {
        format!("Hide {}", branch.title)
    } else {
        format!("Show {}", branch.title)
    };
    let caret_asset = if open {
        "/explorer-media/chevron-down.svg"
    } else {
        "/explorer-media/chevron-right.svg"
    };
    let caret_icon = Button::icon_asset(
        format!("sidebar-expand-{key}-icon"),
        caret_asset,
        14,
        "icon-tint kit-sidebar-muted-icon",
    );
    let caret = button::<SERVER>("Sidebar", &format!("expand-{key}"), caret_label)
        .with_utility_classes("disclosure-trigger kit-sidebar-caret-btn selected-face")
        .with_selected(open)
        .render_with_content(caret_icon, true);

    let branch_row_class = if selected_parent {
        "kit-sidebar-branch-row kit-sidebar-branch-row-active"
    } else {
        "kit-sidebar-branch-row"
    };
    let parent_row = foundation_ui_runtime::html! {
        <Stack class={branch_row_class} axis="horizontal" align="center" spacing="2">
            {parent}
            {caret}
        </Stack>
    };

    let mut first_row = None;
    if open {
        for (index, &(child, title)) in branch.children.iter().enumerate() {
            if !compact && index == 0 && key != "design" {
                let first = context_route::<SERVER>(state, child, title, None, true, true);
                let (name, label) = match key {
                    "playground" => ("sidebar-notifications", "Notifications"),
                    "models" => ("sidebar-models-notifications", "Model notifications"),
                    "documentation" => (
                        "sidebar-documentation-notifications",
                        "Documentation notifications",
                    ),
                    _ => ("sidebar-settings-notifications", "Settings notifications"),
                };
                let sw = Switch::new(name, label, gesture_action::<SERVER>())
                    .with_size(SwitchSize::XSmall)
                    .with_color(SwitchColor::Neutral)
                    .without_label();
                let sw = if SERVER { sw.with_action_state() } else { sw };
                let sw_html = sample_actions::with_class(
                    sw.render(SwitchState {
                        checked: state.notifications,
                        enabled: true,
                    }),
                    "kit-sidebar-switch",
                );
                first_row = Some(foundation_ui_runtime::html! {
                    <Stack class="kit-sidebar-sub-row" axis="horizontal" align="center" spacing="4">
                        {first}
                        <Stack class="kit-sidebar-grow"/>
                        {sw_html}
                    </Stack>
                });
            } else {
                entries.push(sidebar_subroute::<SERVER>(
                    child,
                    title,
                    state.route == child,
                ));
            }
        }
    }

    let mut group = SidebarGroup::new(format!("sidebar-group-{key}"), branch.title, entries)
        .with_header(parent_row)
        .with_entries_classes("kit-sidebar-submenu");
    if let Some(leading) = first_row {
        group = group.with_entries_leading(leading);
    }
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
            <Stack class="kit-sidebar-context-box" spacing="4">
                <Text id="sidebar-context-item" class="kit-sidebar-card-detail">{caption}</Text>
                {dismiss}
            </Stack>
        })
    } else {
        group
    };
    SidebarEntry::Group(group)
}

fn route_tab<const SERVER: bool>(
    key: &str,
    label: impl Into<foundation_ui_runtime::view::template_types::HtmlText>,
) -> Tab {
    let tab = Tab::new(
        sample_actions::name("Sidebar", key),
        label,
        sample_actions::action::<SERVER, Navigation>(),
    );
    if SERVER {
        tab.with_action_state()
    } else {
        tab
    }
}

fn sales_route<const SERVER: bool>(_state: &SidebarState) -> SidebarEntry {
    let icon = chart_pie_icon("sidebar-sales-icon");
    let gear = Button::icon_asset(
        "sidebar-sales-settings",
        "/explorer-media/settings-2.svg",
        14,
        "icon-tint kit-sidebar-muted-icon",
    );
    let face = foundation_ui_runtime::html! {
        <Stack class="kit-sidebar-row-face" axis="horizontal" align="center" spacing="6">
            {icon}
            <Text class="kit-sidebar-row-label">Sales and Marketing</Text>
            <Stack class="kit-sidebar-grow"/>
            {gear}
        </Stack>
    };
    let control = route_tab::<SERVER>("sales", "Sales and Marketing").with_content(face);
    let entry = NavigationTab::new(sample_actions::value("Sidebar", "sales"), control)
        .with_icon(chart_pie_icon("sidebar-sales-compact-icon"));
    SidebarEntry::Route(entry)
}

fn sidebar_route<const SERVER: bool>(
    key: &str,
    label: &str,
    icon_asset: Option<&'static str>,
    selected: bool,
) -> SidebarEntry {
    sidebar_route_with_suffix::<SERVER>(key, label, icon_asset, None, selected)
}

fn sidebar_route_with_suffix<const SERVER: bool>(
    key: &str,
    label: &str,
    icon_asset: Option<&'static str>,
    suffix: Option<Html>,
    _selected: bool,
) -> SidebarEntry {
    let enabled = !matches!(key, "quantum" | "travel");
    let mut control = route_tab::<SERVER>(key, label.to_owned());
    let mut compact_icon = None;
    if let Some(asset) = icon_asset {
        let icon = Button::icon_asset(
            format!("sidebar-{key}-icon"),
            asset,
            15,
            "icon-tint kit-sidebar-icon",
        );
        let label_class = if enabled {
            "kit-sidebar-row-label"
        } else {
            "kit-sidebar-row-disabled"
        };
        let face = foundation_ui_runtime::html! {
            <Stack class="kit-sidebar-row-face" axis="horizontal" align="center" spacing="6">
                {icon}
                <Text class={label_class}>{label}</Text>
                <Stack class="kit-sidebar-grow"/>
                {suffix}
            </Stack>
        };
        control = control.with_content(face);
        compact_icon = Some(Button::icon_asset(
            format!("sidebar-{key}-compact-icon"),
            asset,
            15,
            "icon-tint kit-sidebar-icon",
        ));
    }
    let mut item =
        NavigationTab::new(sample_actions::value("Sidebar", key), control).with_enabled(enabled);
    if let Some(icon) = compact_icon {
        item = item.with_icon(icon);
    }
    SidebarEntry::Route(item)
}

fn sidebar_subroute<const SERVER: bool>(key: &str, label: &str, _selected: bool) -> SidebarEntry {
    let enabled = !matches!(key, "quantum" | "travel");
    let label_class = if enabled {
        "kit-sidebar-sub-label"
    } else {
        "kit-sidebar-row-disabled"
    };
    let face = foundation_ui_runtime::html! {
        <Stack class="kit-sidebar-sub-face" axis="horizontal" align="center" spacing="6">
            <Text class={label_class}>{label}</Text>
        </Stack>
    };
    let control = route_tab::<SERVER>(key, label.to_owned()).with_content(face);
    let item =
        NavigationTab::new(sample_actions::value("Sidebar", key), control).with_enabled(enabled);
    SidebarEntry::Route(item)
}

fn style_sidebar_routes(node: &mut Html, compact: bool) {
    if node.tag.as_ref().and_then(|tag| tag.name()) == Some("Button") {
        let current = node
            .attributes
            .iter()
            .find(|(name, _)| name.name() == Some("class"))
            .map_or("", |(_, val)| val.as_ref());
        let has_custom = current.split_ascii_whitespace().any(|cls| {
            cls.starts_with("kit-sidebar-") || cls == "menu-trigger" || cls == "menu-item"
        });
        if !has_custom {
            let selected = node
                .attributes
                .iter()
                .any(|(name, val)| name.name() == Some("checked") && val.as_ref() == "true");
            let disabled = node
                .attributes
                .iter()
                .any(|(name, val)| name.name() == Some("enabled") && val.as_ref() == "false");
            let base = if compact {
                "kit-sidebar-compact-btn selected-face"
            } else {
                "kit-sidebar-row-btn selected-face"
            };
            sample_actions::add_classes(node, base);
            if selected {
                sample_actions::add_classes(node, "kit-sidebar-row-active");
            }
            if disabled {
                sample_actions::add_classes(node, "kit-sidebar-row-disabled");
            }
        }
    }
    for child in &mut node.children {
        style_sidebar_routes(child, compact);
    }
}

fn gallery_vertical_end_icon(id: &str) -> Html {
    gallery_vertical_end_colored(id, 0xFFFF_FFFF)
}

fn gallery_vertical_end_compact_icon(id: &str) -> Html {
    gallery_vertical_end_colored(id, 0x7171_7AFF)
}

fn gallery_vertical_end_colored(id: &str, color: u32) -> Html {
    use DrawingCommand::{Line as L, Move as M};
    Icon::new(id.to_owned(), "")
        .with_size(16)
        .render_inline(vec![DrawingMark {
            name: "gallery-vertical-end".to_owned(),
            color,
            stroke_width: 0.085,
            commands: vec![
                M([0.28, 0.14]),
                L([0.72, 0.14]),
                M([0.2, 0.3]),
                L([0.8, 0.3]),
                M([0.16, 0.46]),
                L([0.84, 0.46]),
                L([0.84, 0.86]),
                L([0.16, 0.86]),
                L([0.16, 0.46]),
            ],
        }])
        .expect("Use finite icon geometry")
}

fn chart_pie_icon(id: &str) -> Html {
    use DrawingCommand::{Line as L, Move as M};
    Icon::new(id.to_owned(), "")
        .with_size(15)
        .render_inline(vec![DrawingMark {
            name: "chart-pie".to_owned(),
            color: 0x7171_7AFF,
            stroke_width: 0.075,
            commands: vec![
                M([0.5, 0.14]),
                L([0.82, 0.28]),
                L([0.86, 0.52]),
                L([0.5, 0.52]),
                L([0.5, 0.14]),
                M([0.42, 0.22]),
                L([0.16, 0.36]),
                L([0.14, 0.68]),
                L([0.36, 0.86]),
                L([0.68, 0.84]),
                L([0.82, 0.62]),
                L([0.42, 0.62]),
                L([0.42, 0.22]),
            ],
        }])
        .expect("Use finite icon geometry")
}
