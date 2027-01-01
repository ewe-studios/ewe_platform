//! Render the `Dock` Kit parity workspace with multi-group splits, options, and save/restore.

use std::borrow::Cow;

use super::{button, sample_actions, ActionError, ErrorTrace, Html};
use crate::components::{
    dock::{
        DockChrome, DockEdge, DockPanelStyle, DockTabGroup, DockWorkspace, DockWorkspaceSnapshot,
    },
    menus::{Menu, MenuCommand, MenuEntry, MenuPopupPlacement},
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
            let _ = self.workspace.select_tab(panel);
            return Ok(());
        }
        if let Some(panel) = command.strip_prefix("close-") {
            self.options_open = false;
            self.panel_style_open = false;
            let _ = self.workspace.close_panel(panel);
            return Ok(());
        }
        if let Some(group_id) = command.strip_prefix("menu-") {
            self.options_open = false;
            self.panel_style_open = false;
            self.workspace.toggle_group_menu(group_id);
            return Ok(());
        }
        match command {
            "save-layout" => {
                self.options_open = false;
                self.panel_style_open = false;
                self.workspace.save_layout();
            }
            "restore-layout" => {
                self.options_open = false;
                self.panel_style_open = false;
                let _ = self.workspace.restore_layout();
            }
            "options" => {
                self.workspace.close_group_menu();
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
                self.workspace.toggle_edge(DockEdge::Left);
            }
            "toggle-right" => {
                self.options_open = false;
                self.workspace.toggle_edge(DockEdge::Right);
            }
            "toggle-bottom" => {
                self.options_open = false;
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

    fn chrome<const SERVER: bool>() -> DockChrome {
        DockChrome::new(
            super::gesture_action::<SERVER>(),
            sample_actions::action::<SERVER, super::Navigation>(),
        )
        .with_command_value_prefix("Dock/")
        .with_attach_state(SERVER)
    }

    pub(in crate::stories::explorer::panels) fn render<const SERVER: bool>(
        &self,
        detail: bool,
        mobile: bool,
    ) -> Html {
        if !detail {
            return self.render_preview::<SERVER>();
        }
        let toolbar = self.render_toolbar::<SERVER>();
        let chrome = Self::chrome::<SERVER>();
        let workspace = self.workspace.render_workspace_for_mobile(
            mobile,
            &chrome,
            &|panel| Cow::Borrowed(panel_spec(panel).title),
            &render_panel_body,
        );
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
        let chrome = Self::chrome::<SERVER>();
        let explorer = self
            .workspace
            .render_tab_button(&chrome, "explorer", "Explorer", true, false);
        let search = self
            .workspace
            .render_tab_button(&chrome, "search", "Search", false, false);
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
            option_item::<SERVER>("opt-tab-close", "Tab close buttons", opts.tab_close_buttons),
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
}

fn render_panel_body(active: &str) -> Html {
    let spec = panel_spec(active);
    foundation_ui_runtime::html! {
        <Stack id={format!("dock-body-{active}")} class="kit-dock-body">
            <Text id={format!("dock-body-{active}-text")} class="kit-dock-body-text">{spec.body}</Text>
        </Stack>
    }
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
