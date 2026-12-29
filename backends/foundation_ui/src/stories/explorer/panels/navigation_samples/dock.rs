//! Render the `Dock` Kit parity workspace with multi-group splits, options, and save/restore.

use super::{button, sample_actions, ActionError, ErrorTrace, Html};
use crate::{
    components::{
        dock::{
            DockEdge, DockGroupPlacement, DockPanelStyle, DockTabGroup, DockWorkspace,
            DockWorkspaceSnapshot,
        },
        menus::{Menu, MenuCommand, MenuEntry, MenuPopupPlacement},
        Button, Tab,
    },
    shared::layout::DOCK_PANEL_DRAG_CLASS,
};

struct PanelSpec {
    id: &'static str,
    title: &'static str,
    body: &'static str,
}

const PANELS: &[PanelSpec] = &[
    PanelSpec {
        id: "explorer",
        title: "Explorer",
        body: "Drag this tab into the center to open it beside the editor.",
    },
    PanelSpec {
        id: "search",
        title: "Search",
        body: "Two panels can share one tab group.",
    },
    PanelSpec {
        id: "editor",
        title: "Editor",
        body: "Drop a tab near an edge to split this group.",
    },
    PanelSpec {
        id: "preview",
        title: "Preview",
        body: "Drag the divider to resize the two center groups.",
    },
    PanelSpec {
        id: "outline",
        title: "Outline",
        body: "Side docks resize from their inner edge and collapse from the tab bar.",
    },
    PanelSpec {
        id: "terminal",
        title: "Terminal",
        body: "The bottom dock shares the workspace column.",
    },
    PanelSpec {
        id: "problems",
        title: "Problems",
        body: "No problems detected.",
    },
];

fn panel_spec(id: &str) -> &'static PanelSpec {
    PANELS
        .iter()
        .find(|spec| spec.id == id)
        .unwrap_or(&PANELS[2])
}

#[derive(Debug)]
pub(in crate::stories::explorer::panels) struct Gallery {
    workspace: DockWorkspace,
    options_open: bool,
    panel_style_open: bool,
    group_menu: Option<String>,
}

impl Default for Gallery {
    fn default() -> Self {
        let initial = DockWorkspaceSnapshot {
            left: DockTabGroup::new("left", ["explorer", "search"], "explorer"),
            left_open: true,
            left_width: 220,
            center: vec![
                DockTabGroup::new("editor", ["editor"], "editor"),
                DockTabGroup::new("preview", ["preview"], "preview").with_width(320),
            ],
            center_split_width: None,
            bottom: DockTabGroup::new("bottom", ["terminal", "problems"], "terminal"),
            bottom_open: true,
            bottom_height: 160,
            right: DockTabGroup::new("right", ["outline"], "outline"),
            right_open: true,
            right_width: 200,
        };
        Self {
            workspace: DockWorkspace::new(initial),
            options_open: false,
            panel_style_open: false,
            group_menu: None,
        }
    }
}

impl Gallery {
    pub(in crate::stories::explorer::panels) fn change(
        &mut self,
        command: &str,
    ) -> Result<(), ErrorTrace<ActionError>> {
        if let Some(panel) = command.strip_prefix("tab-") {
            self.options_open = false;
            self.panel_style_open = false;
            self.group_menu = None;
            let _ = self.workspace.select_tab(panel);
            return Ok(());
        }
        if let Some(panel) = command.strip_prefix("close-") {
            self.options_open = false;
            self.panel_style_open = false;
            self.group_menu = None;
            let _ = self.workspace.close_panel(panel);
            return Ok(());
        }
        if let Some(group_id) = command.strip_prefix("menu-") {
            self.options_open = false;
            self.panel_style_open = false;
            let next = (self.group_menu.as_deref() != Some(group_id)).then(|| group_id.to_owned());
            self.group_menu = next;
            return Ok(());
        }
        match command {
            "save-layout" => {
                self.options_open = false;
                self.panel_style_open = false;
                self.group_menu = None;
                self.workspace.save_layout();
            }
            "restore-layout" => {
                self.options_open = false;
                self.panel_style_open = false;
                self.group_menu = None;
                let _ = self.workspace.restore_layout();
            }
            "options" => {
                self.group_menu = None;
                self.options_open = !self.options_open;
                if !self.options_open {
                    self.panel_style_open = false;
                }
            }
            "opt-panel-style" => {
                self.panel_style_open = !self.panel_style_open;
            }
            "opt-style-auto" => {
                self.workspace.options.panel_style = DockPanelStyle::Auto;
            }
            "opt-style-tabbar" => {
                self.workspace.options.panel_style = DockPanelStyle::TabBar;
            }
            "opt-lock-layout" => {
                self.workspace.options.lock_layout = !self.workspace.options.lock_layout;
            }
            "opt-tab-close" => {
                self.workspace.options.tab_close_buttons =
                    !self.workspace.options.tab_close_buttons;
            }
            "opt-collapsed-bottom" => {
                self.workspace.options.collapsed_bottom_tab_bar =
                    !self.workspace.options.collapsed_bottom_tab_bar;
            }
            "opt-split-lines" => {
                self.workspace.options.split_divider_lines =
                    !self.workspace.options.split_divider_lines;
            }
            "opt-dock-toggles" => {
                self.workspace.options.dock_toggle_buttons =
                    !self.workspace.options.dock_toggle_buttons;
            }
            "toggle-left" => {
                self.options_open = false;
                self.group_menu = None;
                self.workspace.toggle_edge(DockEdge::Left);
            }
            "toggle-right" => {
                self.options_open = false;
                self.group_menu = None;
                self.workspace.toggle_edge(DockEdge::Right);
            }
            "toggle-bottom" => {
                self.options_open = false;
                self.group_menu = None;
                self.workspace.toggle_edge(DockEdge::Bottom);
            }
            "reset" => *self = Self::default(),
            _ => return Err(super::input_error("Choose a Dock command")),
        }
        Ok(())
    }

    pub(in crate::stories::explorer::panels) fn apply_gesture(
        &mut self,
        source: &str,
        event_name: &str,
        input_value: &str,
    ) -> Result<(), ErrorTrace<ActionError>> {
        if event_name == "change" {
            let value = input_value
                .parse::<u32>()
                .map_err(|_| super::input_error("Use an integer dock extent"))?;
            match source {
                "dock-divider-left" => {
                    self.workspace.resize_left(value);
                    return Ok(());
                }
                "dock-divider-right" => {
                    self.workspace.resize_right(value);
                    return Ok(());
                }
                "dock-divider-bottom" => {
                    self.workspace.resize_bottom(value);
                    return Ok(());
                }
                "dock-divider-center" => {
                    self.workspace.resize_center_primary(value);
                    return Ok(());
                }
                _ => {}
            }
        }
        if matches!(event_name, "tap" | "click") {
            if let Some(panel) = source.strip_prefix("dock-tab-") {
                self.options_open = false;
                self.panel_style_open = false;
                self.group_menu = None;
                let _ = self.workspace.select_tab(panel);
                return Ok(());
            }
            if let Some(rest) = input_value.strip_prefix("drop:") {
                let mut parts = rest.splitn(3, ':');
                if let (Some(zone), Some(group_id), Some(panel)) =
                    (parts.next(), parts.next(), parts.next())
                {
                    let edge = match zone {
                        "left" => Some(DockEdge::Left),
                        "right" => Some(DockEdge::Right),
                        "top" => Some(DockEdge::Top),
                        "bottom" => Some(DockEdge::Bottom),
                        _ => None,
                    };
                    let _ = self.workspace.drop_panel(panel, group_id, edge);
                    return Ok(());
                }
            }
        }
        Err(super::input_error("Use a Dock workspace control"))
    }

    pub(in crate::stories::explorer::panels) fn owns_source(source: &str) -> bool {
        matches!(
            source,
            "dock-divider-left"
                | "dock-divider-right"
                | "dock-divider-bottom"
                | "dock-divider-center"
        ) || source.starts_with("dock-group-")
            || source.starts_with("dock-tab-")
    }

    pub(in crate::stories::explorer::panels) fn render<const SERVER: bool>(
        &self,
        detail: bool,
    ) -> Html {
        if !detail {
            return self.render_preview::<SERVER>();
        }
        let toolbar = self.render_toolbar::<SERVER>();
        let action = super::gesture_action::<SERVER>();
        let workspace = self.workspace.render_workspace(&action, SERVER, &|group, placement| {
            self.render_group::<SERVER>(group, placement)
        });
        foundation_ui_runtime::html! {
            <Stack id="dock-demo" class="kit-dock-page" spacing="0">
                {toolbar}
                <Stack id="dock-workspace-frame" class="kit-dock-workspace-frame">
                    {workspace}
                </Stack>
            </Stack>
        }
    }

    fn render_preview<const SERVER: bool>(&self) -> Html {
        let explorer = self.render_tab_button::<SERVER>("explorer", true, false);
        let search = self.render_tab_button::<SERVER>("search", false, false);
        foundation_ui_runtime::html! {
            <Stack id="dock-preview" class="kit-dock-preview" spacing="0">
                <Stack class="kit-dock-tab-bar" axis="horizontal" spacing="0">
                    {explorer}{search}
                </Stack>
                <Stack class="kit-dock-body">
                    <Text id="dock-preview-body" class="kit-dock-body-text">Drag this tab into the center to open it beside the editor.</Text>
                </Stack>
            </Stack>
        }
    }

    fn render_toolbar<const SERVER: bool>(&self) -> Html {
        let save = button::<SERVER>("Dock", "save-layout", "Save layout")
            .with_utility_classes("kit-dock-tool-btn joined-left selected-face")
            .render(true);
        let has_saved = self.workspace.has_saved_layout();
        let restore_classes = if has_saved {
            "kit-dock-tool-btn joined-center selected-face"
        } else {
            "kit-dock-tool-btn kit-dock-tool-disabled joined-center selected-face"
        };
        let restore = button::<SERVER>("Dock", "restore-layout", "Restore layout")
            .with_utility_classes(restore_classes)
            .render(has_saved);
        let options = self.render_options_menu::<SERVER>();
        foundation_ui_runtime::html! {
            <Stack id="dock-toolbar" class="kit-dock-toolbar" axis="horizontal" spacing="0">
                {save}{restore}{options}
            </Stack>
        }
    }

    fn render_options_menu<const SERVER: bool>(&self) -> Html {
        let opts = self.workspace.options;
        let panel_style_menu = Menu::new(
            "dock-opt-panel-style-wrap",
            "Panel style",
            button::<SERVER>("Dock", "opt-panel-style", "Panel style")
                .with_utility_classes("menu-item kit-dock-menu-row selected-face"),
            vec![
                option_item::<SERVER>(
                    "opt-style-auto",
                    "Auto",
                    opts.panel_style == DockPanelStyle::Auto,
                ),
                option_item::<SERVER>(
                    "opt-style-tabbar",
                    "Tab bar",
                    opts.panel_style == DockPanelStyle::TabBar,
                ),
            ],
        )
        .with_trigger_content(foundation_ui_runtime::html! {
            <Stack class="kit-dock-menu-face" axis="horizontal" spacing="8">
                <Text class="kit-dock-menu-label">Panel style</Text>
                <Stack class="kit-dock-grow"/>
                <Text class="kit-dock-menu-caret">{"›"}</Text>
            </Stack>
        })
        .with_popup_id("dock-opt-panel-style-menu")
        .with_popup_anchor("dock-opt-panel-style")
        .with_popup_placement(MenuPopupPlacement::Branch)
        .with_popup_classes("kit-dock-submenu");

        let entries = vec![
            MenuEntry::Submenu(panel_style_menu, self.panel_style_open),
            option_item::<SERVER>("opt-lock-layout", "Lock layout", opts.lock_layout),
            MenuEntry::Separator,
            option_item::<SERVER>(
                "opt-tab-close",
                "Tab close buttons",
                opts.tab_close_buttons,
            ),
            option_item::<SERVER>(
                "opt-collapsed-bottom",
                "Collapsed bottom tab bar",
                opts.collapsed_bottom_tab_bar,
            ),
            option_item::<SERVER>(
                "opt-split-lines",
                "Split divider lines",
                opts.split_divider_lines,
            ),
            option_item::<SERVER>(
                "opt-dock-toggles",
                "Dock toggle buttons",
                opts.dock_toggle_buttons,
            ),
        ];

        Menu::new(
            "dock-options-wrap",
            "Options",
            button::<SERVER>("Dock", "options", "Options")
                .with_utility_classes("kit-dock-tool-btn joined-right selected-face"),
            entries,
        )
        .with_container_spacing("0")
        .with_popup_id("dock-options-menu")
        .with_popup_anchor("dock-options")
        .with_popup_placement(MenuPopupPlacement::Dropdown)
        .with_popup_classes("kit-dock-options-menu")
        .with_separator_prefix("dock-opt-rule")
        .render(self.options_open)
    }

    fn render_group<const SERVER: bool>(
        &self,
        group: &DockTabGroup,
        placement: DockGroupPlacement,
    ) -> Html {
        let opts = self.workspace.options;
        let state = self.workspace.state();
        let is_tab_bar = group.tabs.len() > 1 || opts.panel_style == DockPanelStyle::TabBar;

        let left_toggle = (placement.is_first_center && opts.dock_toggle_buttons).then(|| {
            let asset = if state.left_open {
                "/explorer-media/panel-left.svg"
            } else {
                "/explorer-media/panel-left-open.svg"
            };
            let label = if state.left_open {
                "Collapse left dock"
            } else {
                "Expand left dock"
            };
            edge_toggle::<SERVER>("left", label, asset, is_tab_bar)
        });
        let right_toggle = (placement.is_last_center && opts.dock_toggle_buttons).then(|| {
            let asset = if state.right_open {
                "/explorer-media/panel-right.svg"
            } else {
                "/explorer-media/panel-right-open.svg"
            };
            let label = if state.right_open {
                "Collapse right dock"
            } else {
                "Expand right dock"
            };
            edge_toggle::<SERVER>("right", label, asset, false)
        });
        let bottom_toggle = (group.id == "bottom" && opts.dock_toggle_buttons).then(|| {
            let asset = if state.bottom_open {
                "/explorer-media/panel-bottom.svg"
            } else {
                "/explorer-media/panel-bottom-open.svg"
            };
            let label = if state.bottom_open {
                "Collapse bottom dock"
            } else {
                "Expand bottom dock"
            };
            edge_toggle::<SERVER>("bottom", label, asset, true)
        });

        let ellipsis_wrap = self.render_group_ellipsis::<SERVER>(group);
        let leading = left_toggle.or(bottom_toggle);
        let header = if is_tab_bar {
            self.render_tab_bar_header::<SERVER>(group, leading, right_toggle, ellipsis_wrap)
        } else {
            Self::render_single_title_header::<SERVER>(
                group,
                opts.lock_layout,
                opts.tab_close_buttons,
                leading,
                right_toggle,
                ellipsis_wrap,
            )
        };

        let body = (!placement.collapsed_bottom).then(|| {
            let active = group.active.as_str();
            let spec = panel_spec(active);
            foundation_ui_runtime::html! {
                <Stack id={format!("dock-body-{active}")} class="kit-dock-body">
                    <Text id={format!("dock-body-{active}-text")} class="kit-dock-body-text">{spec.body}</Text>
                </Stack>
            }
        });

        foundation_ui_runtime::html! {
            <Stack id={format!("dock-group-{}", group.id)} class="kit-dock-group" spacing="0">
                {header}
                {body}
            </Stack>
        }
    }

    fn render_group_ellipsis<const SERVER: bool>(&self, group: &DockTabGroup) -> Html {
        let menu_id = format!("menu-{}", group.id);
        let menu_icon = Button::icon_asset(
            format!("dock-menu-{}-icon", group.id),
            "/explorer-media/ellipsis.svg",
            14,
            "icon-tint kit-dock-icon",
        );
        let active_panel = group.active.as_str();
        let entries = if active_panel == "editor" {
            Vec::new()
        } else {
            let cmd = format!("close-{active_panel}");
            let close = MenuCommand::new(
                sample_actions::name("Dock", &cmd),
                "Close",
                sample_actions::action::<SERVER, super::Navigation>(),
                sample_actions::value("Dock", &cmd),
            )
            .with_utility_classes("kit-dock-menu-row selected-face");
            vec![MenuEntry::Command(if SERVER {
                close.with_action_state()
            } else {
                close
            })]
        };
        Menu::new(
            format!("dock-menu-wrap-{}", group.id),
            "Panel menu",
            button::<SERVER>("Dock", &menu_id, "Panel menu")
                .with_utility_classes("kit-dock-icon-btn selected-face"),
            entries,
        )
        .with_container_spacing("0")
        .with_trigger_content(menu_icon)
        .with_popup_id(format!("dock-group-menu-{}", group.id))
        .with_popup_anchor(format!("dock-menu-{}", group.id))
        .with_popup_placement(MenuPopupPlacement::TopRight)
        .with_popup_classes("kit-dock-group-menu")
        .render(self.group_menu.as_deref() == Some(group.id.as_str()))
    }

    fn render_tab_bar_header<const SERVER: bool>(
        &self,
        group: &DockTabGroup,
        leading: Option<Html>,
        right_toggle: Option<Html>,
        ellipsis_wrap: Html,
    ) -> Html {
        let show_close = self.workspace.options.tab_close_buttons;
        let tabs: Vec<Html> = group
            .tabs
            .iter()
            .map(|panel| {
                let active = panel == &group.active;
                self.render_tab_button::<SERVER>(panel, active, show_close)
            })
            .collect();
        let strip = Tab::render_strip(
            format!("dock-tabs-{}", group.id),
            "kit-dock-tabs-row",
            "0",
            tabs,
        );
        let leading_cell = leading.map(|btn| {
            foundation_ui_runtime::html! {
                <Stack class="kit-dock-strip-leading" axis="horizontal">{btn}</Stack>
            }
        });
        let trailing_cell = foundation_ui_runtime::html! {
            <Stack class="kit-dock-strip-trailing" axis="horizontal" spacing="2">
                {ellipsis_wrap}
                {right_toggle}
            </Stack>
        };
        foundation_ui_runtime::html! {
            <Stack id={format!("dock-header-{}", group.id)} class="kit-dock-tab-bar" axis="horizontal" spacing="0">
                {leading_cell}
                {strip}
                <Stack class="kit-dock-grow"/>
                {trailing_cell}
            </Stack>
        }
    }

    fn render_single_title_header<const SERVER: bool>(
        group: &DockTabGroup,
        lock_layout: bool,
        tab_close_buttons: bool,
        leading: Option<Html>,
        right_toggle: Option<Html>,
        ellipsis_wrap: Html,
    ) -> Html {
        let panel = group.active.as_str();
        let spec = panel_spec(panel);
        let title_tab = Tab::new(
            format!("dock-tab-{panel}"),
            spec.title,
            super::gesture_action::<SERVER>(),
        );
        let title_tab = if SERVER {
            title_tab.with_action_state()
        } else {
            title_tab
        };
        let title_classes = if lock_layout {
            "kit-dock-single-title selected-face"
        } else {
            "kit-dock-single-title selected-face dock-panel-drag"
        };
        let title_btn = sample_actions::with_class(
            title_tab.render(panel.to_owned(), false),
            title_classes,
        );
        let close_btn = (tab_close_buttons && panel != "editor").then(|| {
            let icon = Button::icon_asset(
                format!("dock-close-{panel}-icon"),
                "/explorer-media/close.svg",
                12,
                "icon-tint kit-dock-close-icon",
            );
            button::<SERVER>("Dock", &format!("close-{panel}"), format!("Close {}", spec.title))
                .with_utility_classes("kit-dock-close-btn")
                .render_with_content(icon, true)
        });
        foundation_ui_runtime::html! {
            <Stack id={format!("dock-header-{}", group.id)} class="kit-dock-title-row" axis="horizontal" spacing="4">
                {leading}
                <Stack id={format!("dock-title-{panel}")} class="kit-dock-title-wrap" axis="horizontal">
                    {title_btn}
                </Stack>
                <Stack class="kit-dock-grow"/>
                {close_btn}
                {ellipsis_wrap}
                {right_toggle}
            </Stack>
        }
    }

    fn render_tab_button<const SERVER: bool>(
        &self,
        panel: &str,
        active: bool,
        show_close: bool,
    ) -> Html {
        let spec = panel_spec(panel);
        let state_class = if active {
            "kit-dock-tab kit-dock-tab-active"
        } else {
            "kit-dock-tab kit-dock-tab-inactive"
        };
        let btn_classes = match (active, self.workspace.options.lock_layout) {
            (true, true) => "kit-dock-tab kit-dock-tab-active selected-face".to_owned(),
            (true, false) => {
                format!("kit-dock-tab kit-dock-tab-active selected-face {DOCK_PANEL_DRAG_CLASS}")
            }
            (false, true) => "kit-dock-tab kit-dock-tab-inactive selected-face".to_owned(),
            (false, false) => {
                format!("kit-dock-tab kit-dock-tab-inactive selected-face {DOCK_PANEL_DRAG_CLASS}")
            }
        };
        let tab = Tab::new(
            format!("dock-tab-{panel}"),
            spec.title,
            super::gesture_action::<SERVER>(),
        );
        let tab = if SERVER {
            tab.with_action_state()
        } else {
            tab
        };
        let tab_btn = sample_actions::with_class(tab.render(panel.to_owned(), active), &btn_classes);
        let close_btn = (show_close && panel != "editor").then(|| {
            let icon = Button::icon_asset(
                format!("dock-close-{panel}-icon"),
                "/explorer-media/close.svg",
                12,
                "icon-tint kit-dock-close-icon",
            );
            button::<SERVER>("Dock", &format!("close-{panel}"), format!("Close {}", spec.title))
                .with_utility_classes("kit-dock-close-btn")
                .render_with_content(icon, true)
        });
        foundation_ui_runtime::html! {
            <Stack id={format!("dock-tab-wrap-{panel}")} class={state_class} axis="horizontal" spacing="0">
                {tab_btn}
                {close_btn}
            </Stack>
        }
    }
}

fn edge_toggle<const SERVER: bool>(
    edge: &str,
    label: &str,
    asset: &str,
    in_strip: bool,
) -> Html {
    let icon = Button::icon_asset(
        format!("dock-toggle-{edge}-icon"),
        asset.to_owned(),
        14,
        "icon-tint kit-dock-icon",
    );
    let class = if in_strip {
        "kit-dock-icon-btn kit-dock-strip-toggle"
    } else {
        "kit-dock-icon-btn"
    };
    button::<SERVER>("Dock", &format!("toggle-{edge}"), label.to_owned())
        .with_utility_classes(class)
        .render_with_content(icon, true)
}

fn option_item<const SERVER: bool>(command: &str, label: &str, checked: bool) -> MenuEntry {
    let item = MenuCommand::new(
        sample_actions::name("Dock", command),
        label.to_owned(),
        sample_actions::action::<SERVER, super::Navigation>(),
        sample_actions::value("Dock", command),
    )
    .with_checked(checked)
    .with_utility_classes("kit-dock-menu-row selected-face");
    MenuEntry::Command(if SERVER {
        item.with_action_state()
    } else {
        item
    })
}
