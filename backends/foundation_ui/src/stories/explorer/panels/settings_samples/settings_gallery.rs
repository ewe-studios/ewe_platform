//! Showcase Kit `Settings` groups, search, section navigation, reveal, and reset.

use core::num::NonZeroU32;

use crate::stories::explorer::document::Appearance;
use crate::{
    components::{
        collections::Empty,
        navigation::{Separator, SeparatorAxis},
        pickers::{Select, SelectActions, SelectDismissButton, SelectOption, SelectState},
        visuals::Icon,
        Button, Checkbox, NumberInput, SettingsGroup, SettingsItem, SettingsPage, SettingsSidebar,
        Switch, SwitchColor, SwitchSize, TextInput,
    },
    shared::ui_base::{CheckState, SwitchState},
};

use super::{
    change_action, input_error, replace_sample_target, ActionResult, Context, Document, Html,
    Interaction, Site,
};

const DEFAULT_FONT_SIZE: u64 = 14;
const MIN_FONT_SIZE: u64 = 8;
const MAX_FONT_SIZE: u64 = 72;

const DEFAULT_LINE_HEIGHT: u64 = 12;
const MIN_LINE_HEIGHT: u64 = 8;
const MAX_LINE_HEIGHT: u64 = 32;

const DEFAULT_CLI_PATH: &str = "/usr/local/bin/bash";

const GROUP_VARIANTS: [(&str, &str); 3] = [
    ("normal", "Normal"),
    ("outline", "Outline"),
    ("fill", "Fill"),
];

const GROUP_SIZES: [(&str, &str); 3] = [
    ("medium", "Medium"),
    ("small", "Small"),
    ("xsmall", "XSmall"),
];

const FONT_FAMILIES: [(&str, &str); 4] = [
    ("arial", "Arial"),
    ("helvetica", "Helvetica"),
    ("times-new-roman", "Times New Roman"),
    ("courier-new", "Courier New"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum PageKind {
    #[default]
    General,
    SoftwareUpdate,
    About,
}

impl PageKind {
    const fn title(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::SoftwareUpdate => "Software Update",
            Self::About => "About",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum GroupVariant {
    Normal,
    #[default]
    Outline,
    Fill,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum GroupSize {
    #[default]
    Medium,
    Small,
    XSmall,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Density {
    #[default]
    Comfortable,
    Compact,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RevealRow {
    LineHeight,
    AutoUpdate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ItemId {
    DarkMode,
    AutoSwitchTheme,
    Resettable,
    GroupVariant,
    GroupSize,
    FontFamily,
    FontSize,
    LineHeight,
    DisableSettings,
    Foo,
    OtherRepository,
    Density,
    CliPath,
    EnableNotifications,
    UpdatesAutoUpdate,
    AboutRepository,
    AboutRustDocs,
    AboutWebsite,
}

impl ItemId {
    fn matches(self, needle: &str) -> bool {
        if needle.is_empty() {
            return true;
        }
        let haystack: &[&str] = match self {
            Self::DarkMode => &["dark mode", "switch between light and dark themes."],
            Self::AutoSwitchTheme => &[
                "auto switch theme",
                "automatically switch theme based on system settings.",
            ],
            Self::Resettable => &["resettable", "enable/disable reset button for settings."],
            Self::GroupVariant => &["group variant", "select the variant for setting groups."],
            Self::GroupSize => &["group size", "select the size for the setting group."],
            Self::FontFamily => &["font family", "select the font family for the story."],
            Self::FontSize => &[
                "font size",
                "adjust the font size for better readability between 8 and 72.",
            ],
            Self::LineHeight => &[
                "line height",
                "adjust the line height for better readability between 8 and 32.",
            ],
            Self::DisableSettings => &["disable settings", "lock the other settings."],
            Self::Foo => &["foo", "bar", "find me by searching for my sibling"],
            // Custom repository row has no searchable keyword in the Kit filter.
            Self::OtherRepository => &[],
            Self::Density => &[
                "density",
                "a custom element field with reset support via `on_reset`.",
            ],
            Self::CliPath => &[
                "cli path",
                "path to the cli executable.",
                "this item uses vertical layout.",
            ],
            Self::EnableNotifications => &[
                "enable notifications",
                "receive notifications about updates and news.",
            ],
            Self::UpdatesAutoUpdate => {
                &["auto update", "automatically download and install updates."]
            }
            Self::AboutRepository => &[
                "github repository",
                "open the github repository in your default browser.",
            ],
            Self::AboutRustDocs => &["documentation", "rust doc for the `gpui-component` crate."],
            Self::AboutWebsite => &[
                "website",
                "official website and documentation for the gpui component.",
            ],
        };
        haystack.iter().any(|text| text.contains(needle))
    }
}

fn text_el(id: &str, value: &str, classes: &str) -> Html {
    let id = id.to_owned();
    let value = value.to_owned();
    let classes = classes.to_owned();
    foundation_ui_runtime::html! { <Text id={id} class={classes}>{value}</Text> }
}

fn icon_el(id: &str, asset: &str, size: u8, classes: &str) -> Html {
    let mut icon = Icon::new(id.to_owned(), "")
        .with_utility_classes(classes.to_owned())
        .render(format!("/explorer-media/{asset}.svg"));
    let dim = size.to_string();
    icon.attributes.extend([
        ("width".into(), dim.clone().into()),
        ("height".into(), dim.into()),
    ]);
    icon
}

fn cmd_button<const SERVER: bool>(id: &str, label: &str, classes: &str) -> Button {
    let button = Button::new(id.to_owned(), label.to_owned(), change_action::<SERVER>())
        .with_value(id.to_owned())
        .with_utility_classes(classes.to_owned());
    if SERVER {
        button.with_action_state()
    } else {
        button
    }
}

fn select_control<const SERVER: bool>(
    id: &str,
    rows: &[(&'static str, &'static str)],
    width: u32,
) -> Select {
    let options = rows
        .iter()
        .map(|&(value, label)| SelectOption::new(value, label))
        .collect();
    Select::new(
        id.to_owned(),
        "Please select",
        SelectActions::single(change_action::<SERVER>()),
        options,
    )
    .with_trigger_width(width)
    .with_label_width(width.saturating_sub(36))
    .with_menu_width(width.max(120))
    .with_results_panel(NonZeroU32::new(160).expect("Positive results panel height"))
    .with_dismiss_button(SelectDismissButton::new(
        "settings-select-dismiss",
        "Close",
        "settings-select-dismiss",
    ))
    .with_action_state(SERVER)
}

/// Hold state for the Kit `Settings` gallery panel.
#[derive(Debug)]
pub(super) struct Gallery {
    page: PageKind,
    flags: u8,
    active_group: Option<&'static str>,
    query: String,
    group_variant: SelectState,
    group_size: SelectState,
    font_family: SelectState,
    font_size: u64,
    line_height: u64,
    density: Density,
    cli_path: String,
    revealed: Option<RevealRow>,
    focus_target: Option<&'static str>,
}

const FLAG_GENERAL_EXPANDED: u8 = 1 << 0;
const FLAG_ABOUT_EXPANDED: u8 = 1 << 1;
const FLAG_AUTO_SWITCH_THEME: u8 = 1 << 2;
const FLAG_RESETTABLE: u8 = 1 << 3;
const FLAG_LOCKED: u8 = 1 << 4;
const FLAG_ENABLE_NOTIFICATIONS: u8 = 1 << 5;
const FLAG_UPDATES_AUTO_UPDATE: u8 = 1 << 6;

impl Default for Gallery {
    fn default() -> Self {
        Self {
            page: PageKind::General,
            flags: FLAG_GENERAL_EXPANDED
                | FLAG_RESETTABLE
                | FLAG_ENABLE_NOTIFICATIONS
                | FLAG_UPDATES_AUTO_UPDATE,
            active_group: None,
            query: String::new(),
            group_variant: SelectState::with_selected("outline"),
            group_size: SelectState::with_selected("medium"),
            font_family: SelectState::with_selected("arial"),
            font_size: DEFAULT_FONT_SIZE,
            line_height: DEFAULT_LINE_HEIGHT,
            density: Density::Comfortable,
            cli_path: DEFAULT_CLI_PATH.to_owned(),
            revealed: None,
            focus_target: None,
        }
    }
}

impl Gallery {
    const fn has(&self, flag: u8) -> bool {
        self.flags & flag != 0
    }

    const fn set(&mut self, flag: u8, enabled: bool) {
        if enabled {
            self.flags |= flag;
        } else {
            self.flags &= !flag;
        }
    }

    fn variant(&self) -> GroupVariant {
        match self.group_variant.selected() {
            Some("normal") => GroupVariant::Normal,
            Some("fill") => GroupVariant::Fill,
            _ => GroupVariant::Outline,
        }
    }

    fn size(&self) -> GroupSize {
        match self.group_size.selected() {
            Some("small") => GroupSize::Small,
            Some("xsmall") => GroupSize::XSmall,
            _ => GroupSize::Medium,
        }
    }

    fn close_selects(&mut self) {
        self.group_variant.close();
        self.group_size.close();
        self.font_family.close();
    }

    fn clear_reveal(&mut self) {
        self.revealed = None;
        self.focus_target = None;
    }

    fn needle(&self) -> String {
        self.query.trim().to_ascii_lowercase()
    }

    fn page_has_matches(page: PageKind, needle: &str) -> bool {
        let items: &[ItemId] = match page {
            PageKind::General => &[
                ItemId::DarkMode,
                ItemId::AutoSwitchTheme,
                ItemId::Resettable,
                ItemId::GroupVariant,
                ItemId::GroupSize,
                ItemId::FontFamily,
                ItemId::FontSize,
                ItemId::LineHeight,
                ItemId::DisableSettings,
                ItemId::Foo,
                ItemId::OtherRepository,
                ItemId::Density,
                ItemId::CliPath,
            ],
            PageKind::SoftwareUpdate => &[ItemId::EnableNotifications, ItemId::UpdatesAutoUpdate],
            PageKind::About => &[
                ItemId::AboutRepository,
                ItemId::AboutRustDocs,
                ItemId::AboutWebsite,
            ],
        };
        items.iter().any(|item| item.matches(needle))
    }

    fn displayed_page(&self) -> PageKind {
        let needle = self.needle();
        if needle.is_empty() || Self::page_has_matches(self.page, &needle) {
            return self.page;
        }
        [PageKind::General, PageKind::SoftwareUpdate, PageKind::About]
            .into_iter()
            .find(|&candidate| Self::page_has_matches(candidate, &needle))
            .unwrap_or(self.page)
    }

    fn is_page_dirty(&self, page: PageKind, document: &Document) -> bool {
        match page {
            PageKind::General => {
                matches!(document.appearance, Appearance::Inverted)
                    || self.has(FLAG_AUTO_SWITCH_THEME)
                    || self.variant() != GroupVariant::Outline
                    || self.size() != GroupSize::Medium
                    || self.font_family.selected() != Some("arial")
                    || self.font_size != DEFAULT_FONT_SIZE
                    || self.line_height != DEFAULT_LINE_HEIGHT
                    || self.has(FLAG_LOCKED)
                    || self.density != Density::Comfortable
                    || self.cli_path != DEFAULT_CLI_PATH
            }
            PageKind::SoftwareUpdate => {
                !self.has(FLAG_ENABLE_NOTIFICATIONS) || !self.has(FLAG_UPDATES_AUTO_UPDATE)
            }
            PageKind::About => false,
        }
    }

    fn reset_page(&mut self, page: PageKind, document: &mut Document) {
        match page {
            PageKind::General => {
                document.appearance = Appearance::System;
                self.set(FLAG_AUTO_SWITCH_THEME, false);
                self.group_variant = SelectState::with_selected("outline");
                self.group_size = SelectState::with_selected("medium");
                self.font_family = SelectState::with_selected("arial");
                self.font_size = DEFAULT_FONT_SIZE;
                self.line_height = DEFAULT_LINE_HEIGHT;
                self.set(FLAG_LOCKED, false);
                self.density = Density::Comfortable;
                DEFAULT_CLI_PATH.clone_into(&mut self.cli_path);
            }
            PageKind::SoftwareUpdate => {
                self.set(FLAG_ENABLE_NOTIFICATIONS, true);
                self.set(FLAG_UPDATES_AUTO_UPDATE, true);
            }
            PageKind::About => {}
        }
    }

    fn group_classes(&self) -> String {
        let surface = match self.variant() {
            GroupVariant::Normal => "settings-group-normal",
            GroupVariant::Outline => "settings-group-outline",
            GroupVariant::Fill => "settings-group-fill",
        };
        let pad = match self.size() {
            GroupSize::Medium => "settings-group-size-medium",
            GroupSize::Small => "settings-group-size-small",
            GroupSize::XSmall => "settings-group-size-xsmall",
        };
        format!("{surface} {pad}")
    }

    fn group(
        &self,
        id: &'static str,
        title: &'static str,
        rows: Vec<Html>,
        footer: Option<Html>,
    ) -> Html {
        let mut group = SettingsGroup::new(id, title)
            .with_utility_classes("settings-group-section")
            .with_title_classes("settings-row-heading")
            .with_box_classes(format!("{} settings-group-box-gap", self.group_classes()));
        if let Some(footer) = footer {
            group = group.with_footer(footer);
        }
        group.render(rows)
    }

    fn toolbar<const SERVER: bool>(&self, displayed: PageKind) -> Html {
        let focus_class = |id: &str| {
            if self.focus_target == Some(id) {
                "settings-toolbar-btn focus-on-update"
            } else {
                "settings-toolbar-btn"
            }
        };
        let b1 = cmd_button::<SERVER>(
            "settings-open-general-font",
            "Open General › Font",
            focus_class("settings-open-general-font"),
        )
        .render(true);
        let b2 = cmd_button::<SERVER>(
            "settings-reveal-line-height",
            "Reveal Line Height",
            focus_class("settings-reveal-line-height"),
        )
        .render(true);
        let b3 = cmd_button::<SERVER>(
            "settings-reveal-auto-update",
            "Reveal Auto Update",
            focus_class("settings-reveal-auto-update"),
        )
        .render(true);
        let b4 = cmd_button::<SERVER>(
            "settings-search-update",
            "Search \"update\"",
            focus_class("settings-search-update"),
        )
        .render(true);
        let status = text_el(
            "settings-showing-status",
            &format!("Showing: {}", displayed.title()),
            "settings-row-description",
        );
        foundation_ui_runtime::html! {
            <Stack id="settings-toolbar" axis="horizontal" align="center" spacing="8" class="settings-toolbar explorer-wrapping-row">
                {b1}{b2}{b3}{b4}{status}
            </Stack>
        }
    }

    fn nav_rail<const SERVER: bool>(&self, displayed: PageKind, needle: &str) -> Html {
        let mut search = TextInput::search("settings-search", "Search settings")
            .with_search_icon()
            .with_placeholder("Search...")
            .with_change(change_action::<SERVER>())
            .with_utility_classes("settings-nav-search");
        if SERVER {
            search = search.with_action_state();
        }
        let search = search.render(self.query.clone());

        let mut nav_items = self.nav_general_items::<SERVER>(displayed, needle);
        let show_updates = Self::page_has_matches(PageKind::SoftwareUpdate, needle);
        let show_about = Self::page_has_matches(PageKind::About, needle);
        if show_updates || show_about {
            nav_items.push(SettingsSidebar::group_heading(
                "settings-nav-group-application",
                "Application",
                "settings-nav-group",
            ));
        }
        if show_updates {
            nav_items.push(Self::nav_updates_item::<SERVER>(displayed));
        }
        if show_about {
            nav_items.extend(self.nav_about_items::<SERVER>(displayed, needle));
        }

        SettingsSidebar::new("settings-nav")
            .with_utility_classes("settings-nav-inner")
            .with_list_classes("settings-nav-list-stack")
            .with_header(search)
            .render(nav_items)
    }

    fn rail_classes(selected: bool, depth_1: bool) -> &'static str {
        match (selected, depth_1) {
            (true, true) => {
                "settings-rail-item settings-rail-item-selected selected-face settings-rail-depth-1"
            }
            (true, false) => "settings-rail-item settings-rail-item-selected selected-face",
            (false, true) => "settings-rail-item settings-rail-depth-1",
            (false, false) => "settings-rail-item",
        }
    }

    fn rail_sub_item<const SERVER: bool>(id: &str, label: &str, selected: bool) -> Html {
        let label_text = label.to_owned();
        let face = foundation_ui_runtime::html! {
            <Stack axis="horizontal" align="center" class="kit-combo-face">
                <Text>{label_text}</Text>
            </Stack>
        };
        cmd_button::<SERVER>(id, label, Self::rail_classes(selected, true))
            .with_selected(selected)
            .render_with_content(face, true)
    }

    fn nav_general_items<const SERVER: bool>(
        &self,
        displayed: PageKind,
        needle: &str,
    ) -> Vec<Html> {
        if !Self::page_has_matches(PageKind::General, needle) {
            return Vec::new();
        }
        let mut items = vec![SettingsSidebar::group_heading(
            "settings-nav-group-preferences",
            "Preferences",
            "settings-nav-group",
        )];
        let chevron = if self.has(FLAG_GENERAL_EXPANDED) {
            "chevron-down"
        } else {
            "chevron-right"
        };
        let general_selected = displayed == PageKind::General && self.active_group.is_none();
        let general_icon = icon_el(
            "settings-nav-general-icon",
            "settings-2",
            14,
            "icon-tint kit-combo-icon",
        );
        let general_chevron = icon_el(
            "settings-nav-general-chevron",
            chevron,
            14,
            "icon-tint kit-combo-icon",
        );
        let general_face = foundation_ui_runtime::html! {
            <Stack axis="horizontal" align="center" spacing="6" class="kit-combo-face">
                {general_icon}
                <Text id="settings-nav-general-label">{"General"}</Text>
                <Stack class="kit-combo-fill"/>
                {general_chevron}
            </Stack>
        };
        items.push(
            cmd_button::<SERVER>(
                "settings-nav-general",
                "General",
                Self::rail_classes(general_selected, false),
            )
            .with_selected(general_selected)
            .render_with_content(general_face, true),
        );
        if self.has(FLAG_GENERAL_EXPANDED) || !needle.is_empty() {
            let children: [(&str, &str, &[ItemId]); 3] = [
                (
                    "appearance",
                    "Appearance",
                    &[
                        ItemId::DarkMode,
                        ItemId::AutoSwitchTheme,
                        ItemId::Resettable,
                        ItemId::GroupVariant,
                        ItemId::GroupSize,
                    ],
                ),
                (
                    "font",
                    "Font",
                    &[ItemId::FontFamily, ItemId::FontSize, ItemId::LineHeight],
                ),
                (
                    "other",
                    "Other",
                    &[
                        ItemId::DisableSettings,
                        ItemId::Foo,
                        ItemId::OtherRepository,
                        ItemId::Density,
                        ItemId::CliPath,
                    ],
                ),
            ];
            let mut sub_items = Vec::new();
            for (id, label, group_items) in children {
                if group_items.iter().any(|item| item.matches(needle)) {
                    let selected = displayed == PageKind::General && self.active_group == Some(id);
                    sub_items.push(Self::rail_sub_item::<SERVER>(
                        &format!("settings-nav-general-{id}"),
                        label,
                        selected,
                    ));
                }
            }
            if !sub_items.is_empty() {
                items.push(foundation_ui_runtime::html! {
                    <Stack class="settings-rail-submenu-wrap">
                        <Stack class="settings-rail-submenu">
                            {sub_items}
                        </Stack>
                    </Stack>
                });
            }
        }
        items
    }

    fn nav_updates_item<const SERVER: bool>(displayed: PageKind) -> Html {
        let selected = displayed == PageKind::SoftwareUpdate;
        cmd_button::<SERVER>(
            "settings-nav-software-update",
            "Software Update",
            Self::rail_classes(selected, false),
        )
        .with_selected(selected)
        .render_with_icons(
            Some(icon_el(
                "settings-nav-software-update-icon",
                "cpu",
                14,
                "icon-tint kit-combo-icon",
            )),
            None,
            None,
            "6",
            "co-line",
            true,
        )
    }

    fn nav_about_items<const SERVER: bool>(&self, displayed: PageKind, needle: &str) -> Vec<Html> {
        let chevron = if self.has(FLAG_ABOUT_EXPANDED) {
            "chevron-down"
        } else {
            "chevron-right"
        };
        let about_selected = displayed == PageKind::About && self.active_group.is_none();
        let about_icon = icon_el(
            "settings-nav-about-icon",
            "info",
            14,
            "icon-tint kit-combo-icon",
        );
        let about_chevron = icon_el(
            "settings-nav-about-chevron",
            chevron,
            14,
            "icon-tint kit-combo-icon",
        );
        let about_face = foundation_ui_runtime::html! {
            <Stack axis="horizontal" align="center" spacing="6" class="kit-combo-face">
                {about_icon}
                <Text id="settings-nav-about-label">{"About"}</Text>
                <Stack class="kit-combo-fill"/>
                {about_chevron}
            </Stack>
        };
        let mut items = vec![cmd_button::<SERVER>(
            "settings-nav-about",
            "About",
            Self::rail_classes(about_selected, false),
        )
        .with_selected(about_selected)
        .render_with_content(about_face, true)];
        if self.has(FLAG_ABOUT_EXPANDED) || !needle.is_empty() {
            let links_selected = displayed == PageKind::About && self.active_group == Some("links");
            let links_item =
                Self::rail_sub_item::<SERVER>("settings-nav-about-links", "Links", links_selected);
            items.push(foundation_ui_runtime::html! {
                <Stack class="settings-rail-submenu-wrap">
                    <Stack class="settings-rail-submenu">
                        {links_item}
                    </Stack>
                </Stack>
            });
        }
        items
    }

    fn row(
        row_id: &'static str,
        title: &'static str,
        description: &'static str,
        control: Html,
        highlighted: bool,
        dimmed: bool,
    ) -> Html {
        let mut classes = String::from("settings-row-stack");
        if highlighted {
            classes.push_str(" kit-combo-highlight");
        }
        if dimmed {
            classes.push_str(" kit-carousel-dim");
        }
        SettingsItem::new(row_id, title)
            .with_description(description)
            .with_utility_classes(classes)
            .with_copy_classes("settings-row-copy")
            .with_title_classes("settings-row-label")
            .with_description_classes("settings-row-description")
            .render(control)
    }

    fn switch<const SERVER: bool>(id: &str, label: &str, checked: bool, enabled: bool) -> Html {
        let control = Switch::new(id.to_owned(), label.to_owned(), change_action::<SERVER>())
            .with_size(SwitchSize::Medium)
            .with_color(SwitchColor::Neutral)
            .without_label();
        let control = if SERVER {
            control.with_action_state()
        } else {
            control
        };
        control.render(SwitchState { checked, enabled })
    }

    fn number_field<const SERVER: bool>(
        id: &str,
        label: &str,
        value: u64,
        min: u64,
        max: u64,
        enabled: bool,
    ) -> Html {
        let mut field = TextInput::new(id.to_owned(), label.to_owned())
            .with_change(change_action::<SERVER>())
            .with_utility_classes("settings-stepper-input");
        if SERVER {
            field = field.with_action_state();
        }
        let decrease = (value > min).then(|| (value - 1).to_string().into());
        let increase = (value < max).then(|| (value + 1).to_string().into());
        let mut stepper = NumberInput::managed(field, change_action::<SERVER>()).render_steps(
            value.to_string(),
            decrease,
            increase,
            enabled,
        );
        stepper
            .attributes
            .push(("class".into(), "settings-stepper".into()));
        for (idx, glyph) in [(0usize, "-"), (2usize, "+")] {
            if let Some(btn) = stepper.children.get_mut(idx) {
                btn.attributes
                    .retain(|(attr, _)| attr.name() != Some("class"));
                btn.attributes
                    .push(("class".into(), "settings-stepper-button".into()));
                if let Some(text_node) = btn.children.first_mut() {
                    text_node.text = Some(glyph.into());
                }
            }
        }
        stepper
    }

    fn render_general_groups<const SERVER: bool>(
        &self,
        document: &Document,
        needle: &str,
    ) -> Vec<Html> {
        let mut groups = Vec::new();
        let active = if needle.is_empty() {
            self.active_group
        } else {
            None
        };
        if matches!(active, None | Some("appearance")) {
            if let Some(group) = self.render_appearance_group::<SERVER>(document, needle) {
                groups.push(group);
            }
        }
        if matches!(active, None | Some("appearance" | "font")) {
            if let Some(group) = self.render_font_group::<SERVER>(needle) {
                groups.push(group);
            }
        }
        if let Some(group) = self.render_other_group::<SERVER>(needle) {
            groups.push(group);
        }
        groups
    }

    fn render_appearance_group<const SERVER: bool>(
        &self,
        document: &Document,
        needle: &str,
    ) -> Option<Html> {
        let action = change_action::<SERVER>();
        let dark_mode = matches!(document.appearance, Appearance::Inverted);
        let locked = self.has(FLAG_LOCKED);
        let mut rows = Vec::new();
        if ItemId::DarkMode.matches(needle) {
            rows.push(Self::row(
                "settings-row-dark-mode",
                "Dark Mode",
                "Switch between light and dark themes.",
                Self::switch::<SERVER>("settings-dark-mode", "Dark Mode", dark_mode, !locked),
                false,
                locked,
            ));
        }
        if ItemId::AutoSwitchTheme.matches(needle) {
            let mut checkbox =
                Checkbox::new("settings-auto-switch-theme", "Auto Switch Theme", action);
            if SERVER {
                checkbox = checkbox.with_action_state();
            }
            let state = if self.has(FLAG_AUTO_SWITCH_THEME) {
                CheckState::Checked
            } else {
                CheckState::Unchecked
            };
            rows.push(Self::row(
                "settings-row-auto-switch-theme",
                "Auto Switch Theme",
                "Automatically switch theme based on system settings.",
                checkbox.render(state, !locked),
                false,
                locked,
            ));
        }
        if ItemId::Resettable.matches(needle) {
            rows.push(Self::row(
                "settings-row-resettable",
                "resettable",
                "Enable/Disable reset button for settings.",
                Self::switch::<SERVER>(
                    "settings-resettable",
                    "resettable",
                    self.has(FLAG_RESETTABLE),
                    !locked,
                ),
                false,
                locked,
            ));
        }
        if ItemId::GroupVariant.matches(needle) {
            let select = select_control::<SERVER>("settings-group-variant", &GROUP_VARIANTS, 84);
            rows.push(Self::row(
                "settings-row-group-variant",
                "Group Variant",
                "Select the variant for setting groups.",
                select.render(&self.group_variant, !locked),
                false,
                locked,
            ));
        }
        if ItemId::GroupSize.matches(needle) {
            let select = select_control::<SERVER>("settings-group-size", &GROUP_SIZES, 88);
            rows.push(Self::row(
                "settings-row-group-size",
                "Group Size",
                "Select the size for the setting group.",
                select.render(&self.group_size, !locked),
                false,
                locked,
            ));
        }
        if rows.is_empty() {
            return None;
        }
        Some(self.group("settings-group-appearance", "Appearance", rows, None))
    }

    fn render_font_group<const SERVER: bool>(&self, needle: &str) -> Option<Html> {
        let locked = self.has(FLAG_LOCKED);
        let mut rows = Vec::new();
        if ItemId::FontFamily.matches(needle) {
            let select = select_control::<SERVER>("settings-font-family", &FONT_FAMILIES, 78);
            rows.push(Self::row(
                "settings-row-font-family",
                "Font Family",
                "Select the font family for the story.",
                select.render(&self.font_family, !locked),
                false,
                locked,
            ));
        }
        if ItemId::FontSize.matches(needle) {
            rows.push(Self::row(
                "settings-row-font-size",
                "Font Size",
                "Adjust the font size for better readability between 8 and 72.",
                Self::number_field::<SERVER>(
                    "settings-font-size",
                    "Font Size",
                    self.font_size,
                    MIN_FONT_SIZE,
                    MAX_FONT_SIZE,
                    !locked,
                ),
                false,
                locked,
            ));
        }
        if ItemId::LineHeight.matches(needle) {
            rows.push(Self::row(
                "settings-row-line-height",
                "Line Height",
                "Adjust the line height for better readability between 8 and 32.",
                Self::number_field::<SERVER>(
                    "settings-line-height",
                    "Line Height",
                    self.line_height,
                    MIN_LINE_HEIGHT,
                    MAX_LINE_HEIGHT,
                    !locked,
                ),
                self.revealed == Some(RevealRow::LineHeight),
                locked,
            ));
        }
        if rows.is_empty() {
            return None;
        }
        let footer = text_el(
            "settings-font-footer",
            "Font preferences apply to this story only.",
            "settings-row-description",
        );
        Some(self.group("settings-group-font", "Font", rows, Some(footer)))
    }

    fn render_other_group<const SERVER: bool>(&self, needle: &str) -> Option<Html> {
        let action = change_action::<SERVER>();
        let locked = self.has(FLAG_LOCKED);
        let mut rows = Vec::new();
        if ItemId::DisableSettings.matches(needle) {
            rows.push(Self::row(
                "settings-row-disable-settings",
                "Disable Settings",
                "Lock the other settings.",
                Self::switch::<SERVER>(
                    "settings-disable-settings",
                    "Disable Settings",
                    locked,
                    true,
                ),
                false,
                false,
            ));
        }
        if ItemId::Foo.matches(needle) {
            rows.push(Self::row(
                "settings-row-foo",
                "Foo",
                "Find me by searching for my sibling",
                Self::switch::<SERVER>("settings-foo", "Foo", locked, true),
                false,
                false,
            ));
        }
        if ItemId::OtherRepository.matches(needle) {
            rows.push(Self::render_other_repository::<SERVER>(&action, locked));
        }
        if ItemId::Density.matches(needle) {
            rows.push(self.render_density_row::<SERVER>(locked));
        }
        if ItemId::CliPath.matches(needle) {
            rows.push(self.render_cli_path_row::<SERVER>(&action, locked));
        }
        if rows.is_empty() {
            return None;
        }
        Some(self.group("settings-group-other", "Other", rows, None))
    }

    fn render_other_repository<const SERVER: bool>(action: &str, locked: bool) -> Html {
        let mut repo = Button::new(
            "settings-other-repository",
            "Repository...",
            action.to_owned(),
        )
        .with_utility_classes("kit-confirm-button kit-menu-button")
        .as_link("settings-other-repository");
        if SERVER {
            repo = repo.with_action_state();
        }
        let repo_btn = repo.render_with_icons(
            Some(icon_el(
                "settings-other-repository-icon",
                "globe",
                14,
                "icon-tint kit-combo-icon",
            )),
            None,
            None,
            "6",
            "button-demo-face",
            !locked,
        );
        let row_classes = if locked {
            "settings-row-stack kit-carousel-dim"
        } else {
            "settings-row-stack"
        };
        foundation_ui_runtime::html! {
            <Stack id="settings-row-other-repository" axis="horizontal" align="center" spacing="12" class={row_classes}>
                <Text id="settings-row-other-repository-label" class="settings-row-label settings-row-copy">
                    {"View source, report issues, and follow project updates."}
                </Text>
                {repo_btn}
            </Stack>
        }
    }

    fn render_density_row<const SERVER: bool>(&self, locked: bool) -> Html {
        let comfortable_cls = if self.density == Density::Comfortable {
            "settings-density-active selected-face"
        } else {
            "settings-density-idle"
        };
        let compact_cls = if self.density == Density::Compact {
            "settings-density-active selected-face"
        } else {
            "settings-density-idle"
        };
        let comfortable = cmd_button::<SERVER>(
            "settings-density-comfortable",
            "Comfortable",
            comfortable_cls,
        )
        .with_selected(self.density == Density::Comfortable)
        .render(!locked);
        let compact = cmd_button::<SERVER>("settings-density-compact", "Compact", compact_cls)
            .with_selected(self.density == Density::Compact)
            .render(!locked);
        let reset_btn =
            (self.has(FLAG_RESETTABLE) && self.density != Density::Comfortable).then(|| {
                cmd_button::<SERVER>("settings-density-reset", "Reset Density", "kit-menu-button")
                    .render_with_content(
                        icon_el(
                            "settings-density-reset-icon",
                            "undo-2",
                            14,
                            "icon-tint kit-combo-icon",
                        ),
                        !locked,
                    )
            });
        let controls = foundation_ui_runtime::html! {
            <Stack axis="horizontal" align="center" spacing="4">
                {comfortable}{compact}{reset_btn}
            </Stack>
        };
        Self::row(
            "settings-row-density",
            "Density",
            "A custom element field with reset support via `on_reset`.",
            controls,
            false,
            locked,
        )
    }

    fn render_cli_path_row<const SERVER: bool>(&self, action: &str, locked: bool) -> Html {
        let mut input = TextInput::new("settings-cli-path", "CLI Path")
            .with_change(action.to_owned())
            .with_utility_classes("explorer-input-sm");
        if SERVER {
            input = input.with_action_state();
        }
        let field = input.render_enabled(self.cli_path.clone(), !locked);
        let row_classes = if locked {
            "co-wide kit-carousel-dim"
        } else {
            "co-wide"
        };
        SettingsItem::new("settings-row-cli-path", "CLI Path")
            .with_title_id("settings-cli-path-label")
            .with_description(
                "Path to the CLI executable.\nThis item uses Vertical layout. The title,description, and field are all aligned vertically with width 100%.",
            )
            .with_description_id("settings-cli-path-description")
            .with_vertical_layout()
            .with_utility_classes(row_classes)
            .with_title_classes("kit-combo-label")
            .with_description_classes("kit-combo-description")
            .render(field)
    }

    fn render_updates_groups<const SERVER: bool>(&self, needle: &str) -> Vec<Html> {
        let locked = self.has(FLAG_LOCKED);
        let mut rows = Vec::new();
        if ItemId::EnableNotifications.matches(needle) {
            rows.push(Self::row(
                "settings-row-enable-notifications",
                "Enable Notifications",
                "Receive notifications about updates and news.",
                Self::switch::<SERVER>(
                    "settings-enable-notifications",
                    "Enable Notifications",
                    self.has(FLAG_ENABLE_NOTIFICATIONS),
                    !locked,
                ),
                false,
                locked,
            ));
        }
        if ItemId::UpdatesAutoUpdate.matches(needle) {
            rows.push(Self::row(
                "settings-row-updates-auto-update",
                "Auto Update",
                "Automatically download and install updates.",
                Self::switch::<SERVER>(
                    "settings-updates-auto-update",
                    "Auto Update",
                    self.has(FLAG_UPDATES_AUTO_UPDATE),
                    !locked,
                ),
                self.revealed == Some(RevealRow::AutoUpdate),
                locked,
            ));
        }
        if rows.is_empty() {
            return Vec::new();
        }
        vec![self.group("settings-group-updates", "Updates", rows, None)]
    }

    fn render_about_groups<const SERVER: bool>(&self, needle: &str) -> Vec<Html> {
        let action = change_action::<SERVER>();
        let mut groups = Vec::new();
        if needle.is_empty() && self.active_group != Some("links") {
            let logo = icon_el(
                "settings-about-logo",
                "gallery-vertical-end",
                64,
                "icon-tint kit-combo-label",
            );
            let name = text_el("settings-about-name", "GPUI Component", "kit-title");
            let subtitle = text_el(
                "settings-about-subtitle",
                "Rust GUI components for building fantastic cross-platform desktop application by using GPUI.",
                "kit-combo-description",
            );
            groups.push(foundation_ui_runtime::html! {
                <Stack id="settings-about-hero" class="co-wide" align="center" spacing="12">
                    {logo}{name}{subtitle}
                </Stack>
            });
        }

        let mut link_rows = Vec::new();
        for (item, row_id, title, desc, btn_id, btn_label) in [
            (
                ItemId::AboutRepository,
                "settings-row-about-repository",
                "GitHub Repository",
                "Open the GitHub repository in your default browser.",
                "settings-about-repository",
                "Repository...",
            ),
            (
                ItemId::AboutRustDocs,
                "settings-row-about-rust-docs",
                "Documentation",
                "Rust doc for the `gpui-component` crate.",
                "settings-about-rust-docs",
                "Rust Docs...",
            ),
            (
                ItemId::AboutWebsite,
                "settings-row-about-website",
                "Website",
                "Official website and documentation for the GPUI Component.",
                "settings-about-website",
                "Website...",
            ),
        ] {
            if item.matches(needle) {
                let mut button = Button::new(btn_id, btn_label, action.clone())
                    .with_utility_classes("kit-confirm-button kit-menu-button")
                    .as_link(btn_id);
                if SERVER {
                    button = button.with_action_state();
                }
                link_rows.push(Self::row(
                    row_id,
                    title,
                    desc,
                    button.render(true),
                    false,
                    false,
                ));
            }
        }
        if !link_rows.is_empty() {
            groups.push(self.group("settings-group-links", "Links", link_rows, None));
        }
        groups
    }

    /// Render the full Kit `Settings` gallery with toolbar, navigation, and settings pages.
    pub(super) fn render<const SERVER: bool>(
        &self,
        document: &Document,
        legacy: Option<Html>,
    ) -> Html {
        let displayed = self.displayed_page();
        let needle = self.needle();
        let toolbar = self.toolbar::<SERVER>(displayed);
        let nav = self.nav_rail::<SERVER>(displayed, &needle);

        let page_title = text_el("settings-page-title", displayed.title(), "kit-title");
        let help_btn = (displayed == PageKind::General).then(|| {
            let mut help = Button::new(
                "settings-general-help",
                "General help",
                change_action::<SERVER>(),
            )
            .with_utility_classes("kit-checkbox-help")
            .as_link("settings-general-help");
            if SERVER {
                help = help.with_action_state();
            }
            help.render_with_content(
                icon_el(
                    "settings-general-help-icon",
                    "info",
                    14,
                    "icon-tint kit-combo-icon",
                ),
                true,
            )
        });
        let reset_btn = (self.has(FLAG_RESETTABLE) && self.is_page_dirty(displayed, document))
            .then(|| {
                cmd_button::<SERVER>(
                    "settings-reset-all",
                    "Reset All",
                    "kit-confirm-button kit-menu-button",
                )
                .render_with_icons(
                    Some(icon_el(
                        "settings-reset-all-icon",
                        "undo-2",
                        14,
                        "icon-tint kit-combo-icon",
                    )),
                    None,
                    None,
                    "6",
                    "button-demo-face",
                    true,
                )
            });

        let mut groups = match displayed {
            PageKind::General => self.render_general_groups::<SERVER>(document, &needle),
            PageKind::SoftwareUpdate => self.render_updates_groups::<SERVER>(&needle),
            PageKind::About => self.render_about_groups::<SERVER>(&needle),
        };
        if groups.is_empty() {
            groups.push(Empty::new("settings-no-results", "No results found").render());
        }

        let scroll_classes = if self.revealed.is_some() || self.active_group.is_some() {
            "explorer-results follow-selected-row reveal-tab-focus"
        } else {
            "explorer-results reveal-tab-focus"
        };

        let legacy_slot = legacy.map(|content| {
            foundation_ui_runtime::html! {
                <Stack id="settings-legacy-slot">
                    <Stack class="kit-combo-commands" axis="horizontal">{content}</Stack>
                </Stack>
            }
        });

        let divider = Separator::new("settings-divider", SeparatorAxis::Vertical, false)
            .with_utility_classes("settings-divider")
            .render(None);

        let page_header = foundation_ui_runtime::html! {
            <Stack id="settings-page-header" axis="horizontal" align="center" spacing="8" class="settings-page-header co-line">
                {page_title}{help_btn}{legacy_slot}<Stack class="co-grow"/>{reset_btn}
            </Stack>
        };
        let content_scroll = foundation_ui_runtime::html! {
            <Scroll id="settings-content-scroll" class={scroll_classes}>
                <Stack id="settings-content-list" class="settings-content-stack" spacing="20">
                    {groups}
                </Stack>
            </Scroll>
        };

        SettingsPage::new("settings-gallery")
            .with_body_id("settings-body")
            .with_content_id("settings-page")
            .with_utility_classes("settings-gallery-root kit-combo-section")
            .with_body_classes("settings-body-row")
            .with_sidebar_classes("settings-nav-rail")
            .with_content_classes("settings-page-pane")
            .with_toolbar(toolbar)
            .with_sidebar(nav)
            .with_divider(divider)
            .render(vec![page_header, content_scroll])
    }
}

type SelectEntry<'a> = (&'a str, &'a [(&'a str, &'a str)], usize);

fn select_match<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    site: Site,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    let input = event.input_value.as_str();
    let name = event.event_name.as_str();

    if matches!(name, "tap" | "click") && site.owns(document, "settings-select-dismiss", event) {
        let gallery = &mut document.panel_state.settings_samples.settings_gallery;
        gallery.close_selects();
        gallery.clear_reveal();
        return Some(site.replace::<SERVER>(ctx, document, "Settings"));
    }

    let pairs: [SelectEntry<'_>; 3] = [
        ("settings-group-variant", &GROUP_VARIANTS, 0),
        ("settings-group-size", &GROUP_SIZES, 1),
        ("settings-font-family", &FONT_FAMILIES, 2),
    ];

    for (base, rows, idx) in pairs {
        if matches!(name, "tap" | "click") && site.owns(document, &format!("{base}-trigger"), event)
        {
            let gallery = &mut document.panel_state.settings_samples.settings_gallery;
            if gallery.has(FLAG_LOCKED) {
                return Some(Err(input_error("Unlock settings first")));
            }
            let was_open = match idx {
                0 => gallery.group_variant.is_open(),
                1 => gallery.group_size.is_open(),
                _ => gallery.font_family.is_open(),
            };
            gallery.close_selects();
            gallery.clear_reveal();
            if !was_open {
                match idx {
                    0 => gallery.group_variant.open(),
                    1 => gallery.group_size.open(),
                    _ => gallery.font_family.open(),
                }
            }
            return Some(site.replace::<SERVER>(ctx, document, "Settings"));
        }
        if matches!(name, "tap" | "click" | "change")
            && site.owns(document, &format!("{base}-{input}"), event)
        {
            let gallery = &mut document.panel_state.settings_samples.settings_gallery;
            if gallery.has(FLAG_LOCKED) {
                return Some(Err(input_error("Unlock settings first")));
            }
            let Some(&(key, _)) = rows.iter().find(|(key, _)| *key == input) else {
                return Some(Err(input_error("Choose a valid option")));
            };
            gallery.clear_reveal();
            match idx {
                0 => gallery.group_variant.choose(key),
                1 => gallery.group_size.choose(key),
                _ => gallery.font_family.choose(key),
            }
            return Some(site.replace::<SERVER>(ctx, document, "Settings"));
        }
    }
    None
}

fn number_match<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    site: Site,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    let input = event.input_value.as_str();
    let name = event.event_name.as_str();
    for (id, min, max, is_font_size) in [
        ("settings-font-size", MIN_FONT_SIZE, MAX_FONT_SIZE, true),
        (
            "settings-line-height",
            MIN_LINE_HEIGHT,
            MAX_LINE_HEIGHT,
            false,
        ),
    ] {
        let dec = format!("{id}-decrease");
        let inc = format!("{id}-increase");
        let is_field = site.owns(document, id, event);
        let is_step = site.owns(document, &dec, event) || site.owns(document, &inc, event);
        if (name == "change" && is_field) || (matches!(name, "tap" | "click") && is_step) {
            let gallery = &mut document.panel_state.settings_samples.settings_gallery;
            if gallery.has(FLAG_LOCKED) {
                return Some(Err(input_error("Unlock settings first")));
            }
            let Ok(value) = input.trim().parse::<u64>() else {
                return Some(Err(input_error("Enter a valid number")));
            };
            if !(min..=max).contains(&value) {
                return Some(Err(input_error("Keep the number inside its limits")));
            }
            gallery.clear_reveal();
            if is_font_size {
                gallery.font_size = value;
            } else {
                gallery.line_height = value;
            }
            return Some(site.replace::<SERVER>(ctx, document, "Settings"));
        }
    }
    None
}

fn text_or_toggle_match<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    site: Site,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    let name = event.event_name.as_str();
    let input = event.input_value.as_str();

    if name == "change" && site.owns(document, "settings-search", event) {
        let gallery = &mut document.panel_state.settings_samples.settings_gallery;
        gallery.close_selects();
        gallery.clear_reveal();
        gallery.active_group = None;
        input.clone_into(&mut gallery.query);
        let refresh = site.refresh::<SERVER>(
            ctx,
            document,
            "Settings",
            &["settings-search", "settings-showing-status"],
        );
        if refresh.is_err() {
            return Some(refresh);
        }
        let nav =
            replace_sample_target::<SERVER>(ctx, document, "Settings", site, "settings-nav-list");
        if nav.is_err() {
            return Some(nav);
        }
        return Some(replace_sample_target::<SERVER>(
            ctx,
            document,
            "Settings",
            site,
            "settings-page",
        ));
    }

    if name == "change" && site.owns(document, "settings-cli-path", event) {
        let gallery = &mut document.panel_state.settings_samples.settings_gallery;
        if gallery.has(FLAG_LOCKED) {
            return Some(Err(input_error("Unlock settings first")));
        }
        gallery.clear_reveal();
        input.clone_into(&mut gallery.cli_path);
        let refresh = site.refresh::<SERVER>(ctx, document, "Settings", &["settings-cli-path"]);
        if refresh.is_err() {
            return Some(refresh);
        }
        return Some(replace_sample_target::<SERVER>(
            ctx,
            document,
            "Settings",
            site,
            "settings-page-header",
        ));
    }

    for (id, flag) in [
        ("settings-dark-mode", 0_u8),
        ("settings-auto-switch-theme", FLAG_AUTO_SWITCH_THEME),
        ("settings-resettable", FLAG_RESETTABLE),
        ("settings-disable-settings", FLAG_LOCKED),
        ("settings-foo", FLAG_LOCKED),
        ("settings-enable-notifications", FLAG_ENABLE_NOTIFICATIONS),
        ("settings-updates-auto-update", FLAG_UPDATES_AUTO_UPDATE),
    ] {
        if name == "change" && site.owns(document, id, event) {
            if flag != FLAG_LOCKED
                && document
                    .panel_state
                    .settings_samples
                    .settings_gallery
                    .has(FLAG_LOCKED)
            {
                return Some(Err(input_error("Unlock settings first")));
            }
            let Ok(checked) = input.parse::<bool>() else {
                return Some(Err(input_error("Use a Boolean checked value")));
            };
            if flag == 0 {
                document.appearance = if checked {
                    Appearance::Inverted
                } else {
                    Appearance::System
                };
                document
                    .panel_state
                    .settings_samples
                    .settings_gallery
                    .clear_reveal();
                return Some(refresh_theme_and_settings::<SERVER>(ctx, document, site));
            }
            let gallery = &mut document.panel_state.settings_samples.settings_gallery;
            gallery.clear_reveal();
            gallery.set(flag, checked);
            return Some(site.replace::<SERVER>(ctx, document, "Settings"));
        }
    }
    None
}

fn button_match<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    site: Site,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    if !matches!(event.event_name.as_str(), "tap" | "click") {
        return None;
    }
    for link_id in [
        "settings-general-help",
        "settings-about-repository",
        "settings-about-rust-docs",
        "settings-about-website",
    ] {
        if site.owns(document, link_id, event) {
            return Some(Ok(()));
        }
    }
    if site.owns(document, "settings-other-repository", event) {
        if document
            .panel_state
            .settings_samples
            .settings_gallery
            .has(FLAG_LOCKED)
        {
            return Some(Err(input_error("Unlock settings first")));
        }
        return Some(Ok(()));
    }
    for (button_id, target) in [
        ("settings-open-general-font", "open-general-font"),
        ("settings-reveal-line-height", "reveal-line-height"),
        ("settings-reveal-auto-update", "reveal-auto-update"),
        ("settings-search-update", "search-update"),
        ("settings-nav-general", "nav-general"),
        ("settings-nav-general-appearance", "nav-general-appearance"),
        ("settings-nav-general-font", "nav-general-font"),
        ("settings-nav-general-other", "nav-general-other"),
        ("settings-nav-software-update", "nav-software-update"),
        ("settings-nav-about", "nav-about"),
        ("settings-nav-about-links", "nav-about-links"),
        ("settings-density-comfortable", "density-comfortable"),
        ("settings-density-compact", "density-compact"),
        ("settings-density-reset", "density-reset"),
        ("settings-reset-all", "reset-all"),
    ] {
        if site.owns(document, button_id, event) {
            return Some(apply_button::<SERVER>(ctx, document, site, target));
        }
    }
    None
}

fn apply_button<const SERVER: bool>(
    ctx: &Context,
    document: &mut Document,
    site: Site,
    target: &str,
) -> ActionResult {
    if matches!(
        target,
        "density-comfortable" | "density-compact" | "density-reset"
    ) && document
        .panel_state
        .settings_samples
        .settings_gallery
        .has(FLAG_LOCKED)
    {
        return Err(input_error("Unlock settings first"));
    }
    if target == "reset-all" {
        let displayed = document
            .panel_state
            .settings_samples
            .settings_gallery
            .displayed_page();
        let mut tmp = std::mem::take(&mut document.panel_state.settings_samples.settings_gallery);
        tmp.reset_page(displayed, document);
        tmp.clear_reveal();
        document.panel_state.settings_samples.settings_gallery = tmp;
        return refresh_theme_and_settings::<SERVER>(ctx, document, site);
    }
    let gallery = &mut document.panel_state.settings_samples.settings_gallery;
    gallery.close_selects();
    match target {
        "open-general-font" => {
            gallery.page = PageKind::General;
            gallery.set(FLAG_GENERAL_EXPANDED, true);
            gallery.active_group = Some("font");
            gallery.query.clear();
            gallery.revealed = None;
            gallery.focus_target = Some("settings-open-general-font");
        }
        "reveal-line-height" => {
            gallery.page = PageKind::General;
            gallery.set(FLAG_GENERAL_EXPANDED, true);
            gallery.active_group = Some("font");
            gallery.query.clear();
            gallery.revealed = Some(RevealRow::LineHeight);
            gallery.focus_target = Some("settings-reveal-line-height");
        }
        "reveal-auto-update" => {
            gallery.page = PageKind::SoftwareUpdate;
            gallery.active_group = None;
            gallery.query.clear();
            gallery.revealed = Some(RevealRow::AutoUpdate);
            gallery.focus_target = Some("settings-reveal-auto-update");
        }
        "search-update" => {
            "update".clone_into(&mut gallery.query);
            gallery.revealed = None;
            gallery.active_group = None;
            gallery.focus_target = Some("settings-search-update");
        }
        "nav-general" => {
            let toggle = gallery.page == PageKind::General && gallery.active_group.is_none();
            let expanded = !toggle || !gallery.has(FLAG_GENERAL_EXPANDED);
            gallery.page = PageKind::General;
            gallery.set(FLAG_GENERAL_EXPANDED, expanded);
            gallery.active_group = None;
            gallery.clear_reveal();
        }
        "nav-general-appearance" => gallery.select_general_group("appearance"),
        "nav-general-font" => gallery.select_general_group("font"),
        "nav-general-other" => gallery.select_general_group("other"),
        "nav-software-update" => {
            gallery.page = PageKind::SoftwareUpdate;
            gallery.active_group = None;
            gallery.clear_reveal();
        }
        "nav-about" => {
            let toggle = gallery.page == PageKind::About && gallery.active_group.is_none();
            let expanded = !toggle || !gallery.has(FLAG_ABOUT_EXPANDED);
            gallery.page = PageKind::About;
            gallery.set(FLAG_ABOUT_EXPANDED, expanded);
            gallery.active_group = None;
            gallery.clear_reveal();
        }
        "nav-about-links" => {
            gallery.page = PageKind::About;
            gallery.set(FLAG_ABOUT_EXPANDED, true);
            gallery.active_group = Some("links");
            gallery.clear_reveal();
        }
        "density-comfortable" | "density-reset" => {
            gallery.density = Density::Comfortable;
            gallery.clear_reveal();
        }
        "density-compact" => {
            gallery.density = Density::Compact;
            gallery.clear_reveal();
        }
        _ => {}
    }
    site.replace::<SERVER>(ctx, document, "Settings")
}

impl Gallery {
    fn select_general_group(&mut self, group: &'static str) {
        self.page = PageKind::General;
        self.set(FLAG_GENERAL_EXPANDED, true);
        self.active_group = Some(group);
        self.revealed = None;
        self.focus_target = None;
    }
}

/// Dispatch Explorer events for the Kit `Settings` gallery panel.
pub(super) fn change<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    let Ok(site) = Site::for_panel(document, "Settings") else {
        return None;
    };
    if !matches!(site, Site::Detail) {
        return None;
    }
    select_match::<SERVER, _>(ctx, document, site, event)
        .or_else(|| number_match::<SERVER, _>(ctx, document, site, event))
        .or_else(|| text_or_toggle_match::<SERVER, _>(ctx, document, site, event))
        .or_else(|| button_match::<SERVER, _>(ctx, document, site, event))
}

fn refresh_theme_and_settings<const SERVER: bool>(
    ctx: &Context,
    document: &mut Document,
    site: Site,
) -> ActionResult {
    let is_desktop = ctx
        .get::<foundation_ui_wire::Platform>()
        .is_some_and(|p| *p == foundation_ui_wire::Platform::Desktop);
    if is_desktop && document.mount.is_some() {
        let class = if matches!(document.appearance, Appearance::Inverted) {
            "gallery-shell gallery-opposite"
        } else {
            "gallery-shell"
        };
        let locale = document.locale();
        let shell = foundation_ui_runtime::html! {
            <Stack id="component-catalog" class={class} lang={locale.tag()} dir={locale.direction()}/>
        };
        let render = crate::stories::explorer::document::render_context(ctx, document);
        document.mounted_view()?.refresh(
            &render,
            ctx.receiver(),
            &shell,
            &["component-catalog"],
        )?;
    }
    site.replace::<SERVER>(ctx, document, "Settings")
}
