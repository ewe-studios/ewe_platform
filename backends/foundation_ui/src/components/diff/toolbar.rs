//! Reusable `DiffToolbar` with mode toggles, change navigation, search, and options popover.

use alloc::{
    borrow::{Cow, ToOwned},
    format, vec,
    vec::Vec,
};

use foundation_ui_traits::{Html, HtmlText};

use super::{
    dom::{filler, stack, text_node, DiffActionConfig},
    options::{DiffChangeIndicator, DiffHunkSeparator, DiffInlineMode, DiffSubmenu, DiffViewState},
};
use crate::{
    components::{
        menus::{Menu, MenuCheckSide, MenuCommand, MenuEntry, MenuIcons, MenuPopupPlacement},
        navigation::{Separator, SeparatorAxis},
        overlays::Popover,
        visuals::{DrawingCommand, DrawingMark, Icon},
        Button, Switch, TextInput, TextInputSize,
    },
    shared::ui_base::SwitchState,
};

/// Visible and accessible labels for a [`DiffToolbar`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffToolbarLabels {
    /// Label for the unified layout toggle button.
    pub unified: HtmlText,
    /// Label for the split layout toggle button.
    pub split: HtmlText,
    /// Accessible label for the previous-change navigation button.
    pub previous_change: HtmlText,
    /// Accessible label for the next-change navigation button.
    pub next_change: HtmlText,
    /// Accessible label for the find-in-diff search field.
    pub search_label: HtmlText,
    /// Placeholder text for the find-in-diff search field.
    pub search_placeholder: HtmlText,
    /// Label for the options menu trigger button.
    pub options: HtmlText,
}

impl Default for DiffToolbarLabels {
    fn default() -> Self {
        Self {
            unified: "Unified".into(),
            split: "Split".into(),
            previous_change: "Previous change".into(),
            next_change: "Next change".into(),
            search_label: "Find in the diff".into(),
            search_placeholder: "Find in the diff".into(),
            options: "Options".into(),
        }
    }
}

/// Optional caller-supplied leading submenu inside the Options popover.
#[derive(Clone, Debug)]
pub struct DiffCustomSubmenu {
    /// Command suffix dispatched when toggling this submenu (for example `"sub-example"`).
    pub command: Cow<'static, str>,
    /// Visible label for the submenu trigger row.
    pub label: HtmlText,
    /// Menu entries rendered inside the opened submenu popup.
    pub items: Vec<MenuEntry>,
}

/// Toolbar for switching diff layout, stepping between changes, searching, and configuring display options.
#[derive(Clone, Debug)]
pub struct DiffToolbar {
    actions: DiffActionConfig,
    labels: DiffToolbarLabels,
    custom_submenu: Option<DiffCustomSubmenu>,
}

impl DiffToolbar {
    /// Create a diff toolbar using the supplied action configuration.
    #[must_use]
    pub fn new(actions: DiffActionConfig) -> Self {
        Self {
            actions,
            labels: DiffToolbarLabels::default(),
            custom_submenu: None,
        }
    }

    /// Override localized toolbar labels.
    #[must_use]
    pub fn with_labels(mut self, labels: DiffToolbarLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Add an optional leading submenu (such as a sample or preset picker) to the Options popover.
    #[must_use]
    pub fn with_custom_submenu(mut self, submenu: DiffCustomSubmenu) -> Self {
        self.custom_submenu = Some(submenu);
        self
    }

    /// Render the complete toolbar row for the given [`DiffViewState`].
    #[must_use]
    pub fn render(&self, state: &DiffViewState) -> Html {
        self.render_for_layout(state, state.doc.split, false)
    }

    /// Render the toolbar row with an explicit split state and optional mobile wrapping.
    #[must_use]
    pub fn render_for_layout(&self, state: &DiffViewState, split_mode: bool, mobile: bool) -> Html {
        let unified = self
            .actions
            .button("mode-unified", self.labels.unified.clone())
            .with_selected(!split_mode)
            .with_utility_classes(if split_mode {
                "toolbar-picker-trigger toolbar-item-small kit-diff-mode-btn joined-left selected-face"
            } else {
                "toolbar-picker-trigger toolbar-item-small kit-diff-mode-btn joined-left selected-face color-fill-f5f5f5FF-262626FF"
            })
            .render(true);

        let split = self
            .actions
            .button("mode-split", self.labels.split.clone())
            .with_selected(split_mode)
            .with_utility_classes(if split_mode {
                "toolbar-picker-trigger toolbar-item-small kit-diff-mode-btn joined-right selected-face color-fill-f5f5f5FF-262626FF"
            } else {
                "toolbar-picker-trigger toolbar-item-small kit-diff-mode-btn joined-right selected-face"
            })
            .render(true);

        let has_changes = state.doc.next(None, true).is_some();
        let prev_icon = arrow_icon(&self.actions.id("previous-icon"), true);
        let next_icon = arrow_icon(&self.actions.id("next-icon"), false);
        let previous = self
            .actions
            .button("previous", self.labels.previous_change.clone())
            .with_utility_classes("toolbar-picker-trigger button-demo-small joined-left")
            .render_with_content(prev_icon, has_changes);

        let next = self
            .actions
            .button("next", self.labels.next_change.clone())
            .with_utility_classes("toolbar-picker-trigger button-demo-small joined-right")
            .render_with_content(next_icon, has_changes);

        let search_box = self.render_search_box(state, mobile);
        let options_menu = self.render_options_menu(state);
        let mode_group = stack(
            [
                ("id", self.actions.id("mode-group").into()),
                ("axis", "horizontal".into()),
                ("spacing", "0".into()),
            ],
            vec![unified, split],
        );
        let nav_group = stack(
            [
                ("id", self.actions.id("nav-group").into()),
                ("axis", "horizontal".into()),
                ("spacing", "0".into()),
            ],
            vec![previous, next],
        );

        if mobile {
            let controls_row = stack(
                [
                    ("id", self.actions.id("toolbar-controls").into()),
                    ("axis", "horizontal".into()),
                    ("align", "center".into()),
                    ("spacing", "8".into()),
                    ("width", "100%".into()),
                ],
                vec![mode_group, nav_group, filler(), options_menu],
            );
            stack(
                [
                    ("id", self.actions.id("toolbar").into()),
                    ("class", "example-block kit-diff-toolbar-mobile".into()),
                    ("axis", "vertical".into()),
                    ("spacing", "8".into()),
                    ("width", "100%".into()),
                ],
                vec![controls_row, search_box],
            )
        } else {
            stack(
                [
                    ("id", self.actions.id("toolbar").into()),
                    ("class", "example-block".into()),
                    ("axis", "horizontal".into()),
                    ("align", "center".into()),
                    ("spacing", "8".into()),
                ],
                vec![mode_group, nav_group, filler(), search_box, options_menu],
            )
        }
    }

    fn render_search_box(&self, state: &DiffViewState, mobile: bool) -> Html {
        let mut search_input =
            TextInput::new(self.actions.id("search"), self.labels.search_label.clone())
                .with_placeholder(self.labels.search_placeholder.clone())
                .with_size(TextInputSize::XSmall)
                .with_change(self.actions.field_action.clone())
                .with_submit(self.actions.field_action.clone())
                .with_clear_on_escape()
                .with_local_selection()
                .with_utility_classes("toolbar-search-input");
        if self.actions.attach_state {
            search_input = search_input.with_action_state();
        }
        let search_width = if mobile { "100%" } else { "224" };
        stack(
            [
                ("id", self.actions.id("search-box").into()),
                ("class", "toolbar-search-box".into()),
                ("axis", "horizontal".into()),
                ("align", "center".into()),
                ("width", search_width.into()),
                ("height", "24".into()),
            ],
            vec![search_input.render(state.query.clone())],
        )
    }

    fn render_options_menu(&self, state: &DiffViewState) -> Html {
        let trigger = self
            .actions
            .button("options", self.labels.options.clone())
            .with_utility_classes("editor-diff-options")
            .render(true);

        let mut children = vec![trigger];
        if state.options_open {
            children.push(self.render_options_popup(state));
        }

        stack(
            [
                ("id", self.actions.id("options-wrap").into()),
                ("class", "menu".into()),
                ("spacing", "0".into()),
            ],
            children,
        )
    }

    fn render_options_popup(&self, state: &DiffViewState) -> Html {
        let mut rows = self.render_options_submenus(state);
        rows.push(
            Separator::new(
                self.actions.id("options-rule"),
                SeparatorAxis::Horizontal,
                false,
            )
            .with_utility_classes("kit-menu-rule")
            .render(None),
        );
        rows.push(self.switch_row(
            "switch-tint",
            "Tint changed lines",
            state.options.tint_changed_lines,
        ));
        rows.push(self.switch_row(
            "switch-hover",
            "Highlight hovered line",
            state.options.highlight_hovered_line,
        ));
        rows.push(self.switch_row(
            "switch-wrap",
            "Wrap long lines",
            state.options.wrap_long_lines,
        ));

        let content = stack([("spacing", "2".into())], rows);
        let mut popover = Popover::new(self.actions.id("options-menu"), "Options")
            .with_anchor(self.actions.id("options"))
            .with_utility_classes(
                "menu-entries kit-menu-popup kit-menu-short popup-top-right popup-dropdown popup-gap-4",
            );
        popover.open();
        popover.render(content).expect("Open diff options popover")
    }

    fn render_options_submenus(&self, state: &DiffViewState) -> Vec<Html> {
        let mut rows = Vec::new();
        if let Some(custom) = &self.custom_submenu {
            rows.push(self.submenu_row(
                state,
                custom.command.as_ref(),
                custom.label.as_ref(),
                DiffSubmenu::Custom,
                custom.items.clone(),
            ));
        }
        rows.extend(self.render_context_and_inline_submenus(state));
        rows.extend(self.render_separator_and_indicator_submenus(state));
        rows
    }

    fn render_context_and_inline_submenus(&self, state: &DiffViewState) -> [Html; 2] {
        let cmd = |id, label, checked| self.actions.menu_command(id, label, checked);
        [
            self.submenu_row(
                state,
                "sub-context",
                "Context",
                DiffSubmenu::Context,
                vec![
                    cmd(
                        "ctx-three",
                        "Three context lines",
                        Some(state.doc.context == Some(3) && !state.doc.expanded),
                    ),
                    cmd(
                        "ctx-all",
                        "All supplied context",
                        Some(state.doc.context.is_none()),
                    ),
                    MenuEntry::Separator,
                    cmd("ctx-expand", "Expand all", None),
                    cmd("ctx-collapse", "Collapse all", None),
                ],
            ),
            self.submenu_row(
                state,
                "sub-inline",
                "Inline changes",
                DiffSubmenu::InlineChanges,
                vec![
                    cmd(
                        "inline-words",
                        "Words",
                        Some(state.options.inline_mode == DiffInlineMode::Words),
                    ),
                    cmd(
                        "inline-chars",
                        "Characters",
                        Some(state.options.inline_mode == DiffInlineMode::Characters),
                    ),
                    cmd(
                        "inline-whole",
                        "Whole lines",
                        Some(state.options.inline_mode == DiffInlineMode::WholeLines),
                    ),
                ],
            ),
        ]
    }

    fn render_separator_and_indicator_submenus(&self, state: &DiffViewState) -> [Html; 2] {
        let cmd = |id, label, checked| self.actions.menu_command(id, label, checked);
        [
            self.submenu_row(
                state,
                "sub-separator",
                "Hunk separator",
                DiffSubmenu::HunkSeparator,
                vec![
                    cmd(
                        "sep-header",
                        "Hunk header",
                        Some(state.options.separator == DiffHunkSeparator::HunkHeader),
                    ),
                    cmd(
                        "sep-count",
                        "Hidden line count",
                        Some(state.options.separator == DiffHunkSeparator::HiddenLineCount),
                    ),
                    cmd(
                        "sep-divider",
                        "Divider",
                        Some(state.options.separator == DiffHunkSeparator::Divider),
                    ),
                    cmd(
                        "sep-none",
                        "None",
                        Some(state.options.separator == DiffHunkSeparator::None),
                    ),
                ],
            ),
            self.submenu_row(
                state,
                "sub-indicator",
                "Change indicator",
                DiffSubmenu::ChangeIndicator,
                vec![
                    cmd(
                        "ind-signs",
                        "Signs",
                        Some(state.options.indicator == DiffChangeIndicator::Signs),
                    ),
                    cmd(
                        "ind-bars",
                        "Bars",
                        Some(state.options.indicator == DiffChangeIndicator::Bars),
                    ),
                    cmd(
                        "ind-none",
                        "None",
                        Some(state.options.indicator == DiffChangeIndicator::None),
                    ),
                ],
            ),
        ]
    }

    fn submenu_row(
        &self,
        state: &DiffViewState,
        command: &str,
        label: &str,
        sub: DiffSubmenu,
        items: Vec<MenuEntry>,
    ) -> Html {
        let mut cmd = MenuCommand::new(
            self.actions.id(command),
            label.to_owned(),
            self.actions.command_action.clone(),
            self.actions.command_value(command),
        )
        .with_submenu_indicator(true);
        if self.actions.attach_state {
            cmd = cmd.with_action_state();
        }
        let submenu = Menu::new(
            self.actions.id(&format!("{command}-wrap")),
            label.to_owned(),
            Button::passive(
                self.actions.id(&format!("{command}-stub")),
                label.to_owned(),
            ),
            items,
        )
        .with_rich_items(true)
        .with_check_side(MenuCheckSide::Left)
        .with_icons(MenuIcons::from_root(self.actions.icon_root.as_ref()))
        .with_popup_id(self.actions.id(&format!("{command}-menu")))
        .with_popup_anchor(self.actions.id(command))
        .with_popup_placement(MenuPopupPlacement::Branch)
        .with_popup_classes("kit-menu-popup kit-menu-subpanel");
        let row = cmd.render_rich(MenuCheckSide::Left, &MenuIcons::default());
        if state.submenu == Some(sub) {
            let popup = submenu.render_popup();
            stack([("spacing", "0".into())], vec![row, popup])
        } else {
            row
        }
    }

    fn switch_row(&self, suffix: &str, label: &'static str, checked: bool) -> Html {
        let mut toggle = Switch::new(
            self.actions.id(suffix),
            label,
            self.actions.field_action.clone(),
        )
        .without_label();
        if self.actions.attach_state {
            toggle = toggle.with_action_state();
        }
        let switch_html = toggle.render(SwitchState {
            checked,
            enabled: true,
        });
        stack(
            [
                ("class", "kit-menu-row".into()),
                ("axis", "horizontal".into()),
                ("align", "center".into()),
                ("spacing", "8".into()),
                ("width", "100%".into()),
            ],
            vec![
                text_node(None, Some("kit-menu-ink".into()), label),
                filler(),
                switch_html,
            ],
        )
    }
}

fn arrow_icon(id: &str, up: bool) -> Html {
    let commands = if up {
        vec![
            DrawingCommand::Move([0.5, 0.79]),
            DrawingCommand::Line([0.5, 0.21]),
            DrawingCommand::Move([0.21, 0.5]),
            DrawingCommand::Line([0.5, 0.21]),
            DrawingCommand::Line([0.79, 0.5]),
        ]
    } else {
        vec![
            DrawingCommand::Move([0.5, 0.21]),
            DrawingCommand::Line([0.5, 0.79]),
            DrawingCommand::Move([0.79, 0.5]),
            DrawingCommand::Line([0.5, 0.79]),
            DrawingCommand::Line([0.21, 0.5]),
        ]
    };
    let mut icon = Icon::new(id.to_owned(), "")
        .with_utility_classes("icon-tint kit-menu-ink")
        .render_inline(vec![DrawingMark {
            name: id.into(),
            color: 0x1717_17FF,
            stroke_width: 0.083,
            commands,
        }])
        .expect("Arrow drawing uses valid unit coordinates");
    icon.attributes.extend([
        ("width".into(), "14".into()),
        ("height".into(), "14".into()),
    ]);
    icon
}
