//! Render the `Tabs` Kit parity examples with size, width, overflow, and dynamic reorder controls.

use std::borrow::Cow;

use foundation_context::Ctx;
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use super::Site;
use crate::{
    components::{
        menus::{Menu, MenuCommand, MenuEntry, MenuPopupPlacement},
        navigation::{NavigationTab, Separator, SeparatorAxis, Tabs},
        visuals::{DrawingCommand, DrawingMark, Icon},
        Button, Tab,
    },
    shared::tabs::{TabSize, TabStyle, TAB_SCROLL_CLASS},
    stories::explorer::document::{input_error, with_state},
};

const OVERVIEW: &str = "tabs-overview";
const DETAILS: &str = "tabs-details";
const SELECTED: &str = "tabs-selected";
const COUNT: &str = "tabs-selection-count";
const MORE: &str = "tabs-more";
const RESET: &str = "tabs-reset";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ToolbarMenu {
    Size,
    Width,
    Options,
}

#[derive(Debug)]
pub(super) struct State {
    selected: &'static str,
    selections: usize,
    more: bool,
    rows: [Row; 8],
    size: TabSize,
    max_width: Option<u16>,
    show_more: bool,
    open_menu: Option<ToolbarMenu>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            selected: "overview",
            selections: 0,
            more: false,
            rows: examples(),
            size: TabSize::Medium,
            max_width: None,
            show_more: false,
            open_menu: None,
        }
    }
}

pub(super) fn title(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Tabs")
}

fn tab<const SERVER: bool>(id: impl Into<Cow<'static, str>>, label: Cow<'static, str>) -> Tab {
    let tab = Tab::new(id, label, action::<SERVER>());
    if SERVER {
        tab.with_action_state()
    } else {
        tab
    }
}

#[derive(Clone, Debug)]
struct Row {
    name: &'static str,
    style: TabStyle,
    keys: Vec<String>,
    selected: Option<String>,
    next: usize,
    more: bool,
    context: Option<String>,
}

impl Row {
    fn new(name: &'static str, style: TabStyle, keys: &[&str]) -> Self {
        Self {
            name,
            style,
            keys: keys.iter().map(|key| (*key).to_owned()).collect(),
            selected: keys.first().map(|key| (*key).to_owned()),
            next: keys.len(),
            more: false,
            context: None,
        }
    }

    fn id(&self, key: &str) -> String {
        format!("tabs-{}-{key}", self.name)
    }

    fn enabled(&self, key: &str) -> bool {
        key != "profile" || !matches!(self.name, "standard" | "pill" | "outline")
    }

    fn label(&self, key: &str, ctx: &Ctx) -> Cow<'static, str> {
        match key {
            "account" => foundation_i18n::text!(ctx, "Account"),
            "profile" => foundation_i18n::text!(ctx, "Profile"),
            "documents" if matches!(self.name, "pill" | "outline") => {
                foundation_i18n::text!(ctx, "Documents & Files")
            }
            "documents" => foundation_i18n::text!(ctx, "Documents"),
            "mail" => foundation_i18n::text!(ctx, "Mail"),
            "appearance" => foundation_i18n::text!(ctx, "Appearance"),
            "settings" => foundation_i18n::text!(ctx, "Settings"),
            "about" => foundation_i18n::text!(ctx, "About"),
            "license" => foundation_i18n::text!(ctx, "License"),
            "bot" => foundation_i18n::text!(ctx, "Assistant"),
            "calendar" => foundation_i18n::text!(ctx, "Calendar"),
            "map" => foundation_i18n::text!(ctx, "Map"),
            _ => foundation_i18n::text!(ctx, "Tab {key}", key = key),
        }
    }

    fn move_tab(&mut self, command: &str, key: &str, owns: impl Fn(&str) -> bool) -> bool {
        let Some(from) = self
            .keys
            .iter()
            .position(|item| item == key && self.enabled(item))
        else {
            return false;
        };
        let Some(target) = self
            .keys
            .iter()
            .position(|item| owns(&self.id(item)) && self.enabled(item))
        else {
            return false;
        };
        let to = match command {
            "before" | "after" if from != target => {
                target + usize::from(command == "after") - usize::from(from < target)
            }
            "previous" if from == target && from > 0 => from - 1,
            "next" if from == target && from + 1 < self.keys.len() => from + 1,
            "context" if from == target => {
                self.context = Some(key.to_owned());
                return true;
            }
            _ => return false,
        };
        let moved = self.keys.remove(from);
        self.keys.insert(to, moved);
        self.context = None;
        true
    }

    fn edit(&mut self, value: &str) -> bool {
        let active = self
            .keys
            .iter()
            .position(|key| Some(key) == self.selected.as_ref())
            .unwrap_or_default();
        match value {
            "add" => {
                let key = self.next.to_string();
                self.next += 1;
                self.keys.push(key);
                self.selected = self.keys.last().cloned();
                self.context = None;
                return true;
            }
            "remove" if self.keys.len() > 1 => {
                self.keys.pop();
            }
            "menu" if self.context.is_some() => self.context = None,
            _ => {
                let Some(index) = self
                    .keys
                    .iter()
                    .position(|key| Some(key) == self.context.as_ref())
                else {
                    return false;
                };
                match value {
                    "close" if self.keys.len() > 1 => {
                        self.keys.remove(index);
                    }
                    "close-others" if self.keys.len() > 1 => {
                        self.keys = vec![self.keys[index].clone()];
                    }
                    "close-right" if index + 1 < self.keys.len() => self.keys.truncate(index + 1),
                    _ => return false,
                }
            }
        }
        self.selected = self.keys.get(active).or_else(|| self.keys.last()).cloned();
        self.context = None;
        true
    }

    fn apply(&mut self, value: &str, owns: impl Fn(&str) -> bool) -> bool {
        if let Some((command, key)) = value.split_once(':') {
            return self.name == "dynamic" && self.move_tab(command, key, owns);
        }
        if self.enabled(value)
            && self.keys.iter().any(|key| key == value)
            && (owns(&self.id(value)) || (self.more && owns(&self.id(&format!("menu-{value}")))))
        {
            self.selected = Some(value.to_owned());
            self.more = false;
            self.context = None;
            return true;
        }
        if !owns(&self.id(value)) {
            return false;
        }
        if value == "more" {
            self.more = !self.more;
            return true;
        }
        self.name == "dynamic" && self.edit(value)
    }

    fn choice<const SERVER: bool>(&self, key: &str, state: &State, ctx: &Ctx) -> Tab {
        let label = self.label(key, ctx);
        let mut item = tab::<SERVER>(self.id(key), label)
            .with_style(self.style)
            .with_size(state.size);
        if matches!(key, "bot" | "map" | "calendar") {
            let asset = match key {
                "bot" => "/explorer-media/bot.svg",
                "calendar" => "/explorer-media/calendar.svg",
                _ => "/explorer-media/map.svg",
            };
            return item.with_content(Button::icon_asset(
                self.id(&format!("{key}-glyph")),
                asset,
                14,
                "icon-tint kit-tabs-glyph-icon",
            ));
        }
        if let Some(width) = state.max_width {
            item = item.with_max_width(width);
        }
        match self.name {
            "fill" => item.with_equal_width(),
            "folder" | "dynamic" => {
                let dynamic = self.name == "dynamic";
                let book = dynamic.then(|| {
                    Button::icon_asset(
                        self.id(&format!("book-{key}")),
                        "/explorer-media/book-open.svg",
                        14,
                        "icon-tint kit-tabs-glyph-icon",
                    )
                });
                if dynamic {
                    item = item.with_editing();
                }
                item.with_closable_content(self.id(&format!("close-{key}")), book)
            }
            _ => item,
        }
    }

    fn tools<const SERVER: bool>(&self, ctx: &Ctx) -> Html {
        let can_remove = self.keys.len() > 1;
        let add = button::<SERVER>(
            self.id("add"),
            "add",
            foundation_i18n::text!(ctx, "Add Tab"),
        )
        .with_utility_classes("kit-tabs-tool-btn joined-left selected-face")
        .render(true);
        let remove_cls = if can_remove {
            "kit-tabs-tool-btn joined-right selected-face"
        } else {
            "kit-tabs-tool-btn kit-tabs-tool-disabled joined-right selected-face"
        };
        let remove = button::<SERVER>(
            self.id("remove"),
            "remove",
            foundation_i18n::text!(ctx, "Remove Last"),
        )
        .with_utility_classes(remove_cls)
        .render(can_remove);
        foundation_ui_runtime::html! {
            <Stack class="kit-tabs-dynamic-tools" axis="horizontal" spacing="0">
                {add}{remove}
            </Stack>
        }
    }

    fn menu<const SERVER: bool>(&self, ctx: &Ctx) -> Option<Html> {
        let index = self
            .keys
            .iter()
            .position(|key| Some(key) == self.context.as_ref())?;
        let commands = [
            (
                "close",
                foundation_i18n::text!(ctx, "Close"),
                self.keys.len() > 1,
            ),
            (
                "close-others",
                foundation_i18n::text!(ctx, "Close Others"),
                self.keys.len() > 1,
            ),
            (
                "close-right",
                foundation_i18n::text!(ctx, "Close to the Right"),
                index + 1 < self.keys.len(),
            ),
        ];
        let entries = commands
            .into_iter()
            .map(|(key, label, enabled)| {
                let command = MenuCommand::new(self.id(key), label, action::<SERVER>(), key)
                    .with_enabled(enabled)
                    .with_utility_classes("kit-tabs-menu-row selected-face");
                MenuEntry::Command(if SERVER {
                    command.with_action_state()
                } else {
                    command
                })
            })
            .collect();
        let title = self.label(&self.keys[index], ctx);
        let trigger = button::<SERVER>(self.id("menu"), "menu", title.clone())
            .with_utility_classes("kit-tabs-tool-btn selected-face");
        Some(
            Menu::new(self.id("commands"), title, trigger, entries)
                .with_popup_placement(MenuPopupPlacement::Dropdown)
                .with_popup_classes("kit-tabs-menu")
                .render(true),
        )
    }

    fn strip<const SERVER: bool>(&self, state: &State, ctx: &Ctx) -> Html {
        let selected = self.selected.as_deref().unwrap_or_default();
        let name = self.id("strip");
        if !matches!(self.name, "dynamic" | "fill") && state.show_more {
            let choices = self
                .keys
                .iter()
                .map(|key| {
                    NavigationTab::new(key.clone(), self.choice::<SERVER>(key, state, ctx))
                        .with_enabled(self.enabled(key))
                })
                .collect::<Vec<_>>();
            let more =
                button::<SERVER>(self.id("more"), "more", foundation_i18n::text!(ctx, "More"))
                    .with_utility_classes("kit-tabs-more-btn selected-face");
            return Tabs::new(name, selected.to_owned()).render_with_menu(
                &choices,
                2,
                (&more, self.more),
                &self.id("menu-"),
            );
        }
        let choices = self
            .keys
            .iter()
            .map(|key| {
                let enabled = self.enabled(key);
                let mut rendered = self.choice::<SERVER>(key, state, ctx).render_enabled(
                    key.clone(),
                    selected == key.as_str(),
                    enabled,
                );
                if !enabled {
                    super::sample_actions::add_classes(&mut rendered, "kit-tab-disabled");
                }
                if state.size == TabSize::Medium {
                    let extra = match self.name {
                        "underline" => "kit-tabs-gallery-tab kit-tabs-gallery-underline",
                        "standard" => "kit-tabs-gallery-tab kit-tabs-gallery-standard",
                        "pill" => "kit-tabs-gallery-tab kit-tabs-gallery-pill",
                        "outline" => "kit-tabs-gallery-tab kit-tabs-gallery-outline",
                        _ => "kit-tabs-gallery-tab",
                    };
                    super::sample_actions::add_classes(&mut rendered, extra);
                }
                rendered
            })
            .collect::<Vec<_>>();
        let classes = if self.name == "fill" {
            "tab-fill-strip"
        } else {
            TAB_SCROLL_CLASS
        };
        let spacing = match self.name {
            "underline" | "pill" | "outline" => "12",
            "segmented" | "dynamic" | "fill" => "2",
            _ => "0",
        };
        Tab::render_strip(name, classes, spacing, choices)
    }

    #[allow(clippy::too_many_lines)]
    fn render<const SERVER: bool>(
        &self,
        state: &State,
        ctx: &Ctx,
        title: Cow<'static, str>,
        description: Option<Cow<'static, str>>,
    ) -> Html {
        let title_id = self.id("title");
        let frame_id = self.id("frame");
        let strip = self.strip::<SERVER>(state, ctx);
        let menu = self.menu::<SERVER>(ctx);
        let tools = (self.name == "dynamic").then(|| self.tools::<SERVER>(ctx));

        let body = match self.name {
            "standard" => {
                let prev = Button::icon_asset(
                    "tabs-standard-previous",
                    "/explorer-media/arrow-left.svg",
                    14,
                    "icon-tint kit-tabs-strip-icon",
                );
                let next = Icon::new("tabs-standard-next", "")
                    .with_size(14)
                    .with_utility_classes("kit-tabs-strip-icon")
                    .render_inline(arrow_right_marks())
                    .expect("Valid arrow-right icon marks");
                let inbox = Button::icon_asset(
                    "tabs-standard-inbox",
                    "/explorer-media/inbox.svg",
                    14,
                    "icon-tint kit-tabs-strip-icon",
                );
                let ellipsis = Button::icon_asset(
                    "tabs-standard-ellipsis",
                    "/explorer-media/ellipsis.svg",
                    14,
                    "icon-tint kit-tabs-strip-icon",
                );
                foundation_ui_runtime::html! {
                    <Stack class="kit-tabs-standard-bar" axis="horizontal" align="center" spacing="4">
                        <Stack class="kit-tabs-affix" axis="horizontal" align="center" spacing="4">
                            {prev}{next}
                        </Stack>
                        {strip}
                        <Stack class="kit-tabs-grow"/>
                        <Stack class="kit-tabs-affix" axis="horizontal" align="center" spacing="6">
                            {inbox}{ellipsis}
                        </Stack>
                    </Stack>
                }
            }
            "underline" => {
                let rule = Separator::new(self.id("rule"), SeparatorAxis::Horizontal, false)
                    .with_utility_classes("kit-tabs-underline-tail")
                    .render(None);
                foundation_ui_runtime::html! {
                    <Stack class="kit-tabs-underline-wrap" axis="horizontal" align="end" spacing="0">
                        {strip}
                        {rule}
                    </Stack>
                }
            }
            "pill" | "outline" => foundation_ui_runtime::html! {
                <Stack class="kit-tabs-row-wrap" axis="horizontal" align="center" spacing="12">
                    {strip}
                </Stack>
            },
            "segmented" | "fill" => foundation_ui_runtime::html! {
                <Stack class="kit-tabs-segmented-track" axis="horizontal" align="center" spacing="0">
                    {strip}
                </Stack>
            },
            "folder" => {
                let add = Button::icon_asset(
                    "tabs-folder-add",
                    "/explorer-media/plus.svg",
                    14,
                    "icon-tint kit-tabs-strip-icon",
                );
                foundation_ui_runtime::html! {
                    <Stack class="kit-tabs-folder-box" spacing="0">
                        <Stack class="kit-tabs-folder-bar" axis="horizontal" align="center" spacing="4">
                            {strip}
                            <Stack class="kit-tabs-grow"/>
                            <Stack class="kit-tabs-affix" axis="horizontal" align="center">{add}</Stack>
                        </Stack>
                        <Stack class="kit-tabs-folder-body" height="80"/>
                    </Stack>
                }
            }
            "dynamic" => foundation_ui_runtime::html! {
                <Stack class="kit-tabs-dynamic-col" align="center" spacing="16">
                    {tools}
                    <Stack class="kit-tabs-segmented-track" axis="horizontal" align="center" spacing="0">
                        {strip}
                    </Stack>
                    {menu}
                </Stack>
            },
            _ => strip,
        };

        let desc = description.map(|copy| {
            foundation_ui_runtime::html! {
                <Text id={self.id("description")} class="kit-tabs-section-desc">{copy}</Text>
            }
        });

        foundation_ui_runtime::html! {
            <Stack class="kit-tabs-section" spacing="12">
                <Stack spacing="2">
                    <Text id={title_id} class="kit-tabs-section-title">{title}</Text>
                    {desc}
                </Stack>
                <Stack id={frame_id} class="kit-tabs-frame" align="center">
                    {body}
                </Stack>
            </Stack>
        }
    }
}

fn examples() -> [Row; 8] {
    let pages = &[
        "account",
        "profile",
        "documents",
        "mail",
        "appearance",
        "settings",
        "about",
        "license",
    ];
    [
        Row::new("standard", TabStyle::Standard, pages),
        Row::new("underline", TabStyle::Underline, pages),
        Row::new("pill", TabStyle::Pill, pages),
        Row::new("outline", TabStyle::Outline, pages),
        Row::new(
            "segmented",
            TabStyle::Segmented,
            &[
                "bot",
                "calendar",
                "map",
                "appearance",
                "settings",
                "about",
                "license",
            ],
        ),
        Row::new("folder", TabStyle::Folder, pages),
        Row::new("dynamic", TabStyle::Segmented, &["0", "1", "2"]),
        Row::new("fill", TabStyle::Segmented, &["about", "profile"]),
    ]
}

fn action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerSelect, String>()
    } else {
        typed_action_reference::<LocalSelect, String>()
    }
}

fn button<const SERVER: bool>(name: String, key: &str, label: Cow<'static, str>) -> Button {
    let button = Button::new(name, label, action::<SERVER>()).with_value(key.to_owned());
    if SERVER {
        button.with_action_state()
    } else {
        button
    }
}

fn menu_command<const SERVER: bool>(
    name: &'static str,
    key: &'static str,
    label: Cow<'static, str>,
    checked: bool,
) -> MenuEntry {
    let cmd = MenuCommand::new(name, label, action::<SERVER>(), key)
        .with_checked(checked)
        .with_utility_classes("kit-tabs-menu-row selected-face");
    MenuEntry::Command(if SERVER { cmd.with_action_state() } else { cmd })
}

#[allow(clippy::too_many_lines)]
fn toolbar<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let size_name = match state.size {
        TabSize::XSmall => foundation_i18n::text!(ctx, "XSmall"),
        TabSize::Small => foundation_i18n::text!(ctx, "Small"),
        TabSize::Medium => foundation_i18n::text!(ctx, "Medium"),
        TabSize::Large => foundation_i18n::text!(ctx, "Large"),
    };
    let size_label: Cow<'static, str> = format!("Size: {size_name}").into();
    let xsmall_label = foundation_i18n::text!(ctx, "XSmall");
    let small_label = foundation_i18n::text!(ctx, "Small");
    let medium_label = foundation_i18n::text!(ctx, "Medium");
    let large_label = foundation_i18n::text!(ctx, "Large");
    let size_entries = vec![
        menu_command::<SERVER>(
            "tabs-size-xsmall",
            "size-xsmall",
            xsmall_label,
            state.size == TabSize::XSmall,
        ),
        menu_command::<SERVER>(
            "tabs-size-small",
            "size-small",
            small_label,
            state.size == TabSize::Small,
        ),
        menu_command::<SERVER>(
            "tabs-size-medium",
            "size-medium",
            medium_label,
            state.size == TabSize::Medium,
        ),
        menu_command::<SERVER>(
            "tabs-size-large",
            "size-large",
            large_label,
            state.size == TabSize::Large,
        ),
    ];
    let size_menu = Menu::new(
        "tabs-size-wrap",
        size_label.clone(),
        button::<SERVER>("tabs-size".into(), "menu-size", size_label)
            .with_utility_classes("kit-tabs-tool-btn joined-left selected-face"),
        size_entries,
    )
    .with_container_spacing("0")
    .with_popup_id("tabs-size-menu")
    .with_popup_anchor("tabs-size")
    .with_popup_placement(MenuPopupPlacement::Dropdown)
    .with_popup_classes("kit-tabs-menu")
    .render(state.open_menu == Some(ToolbarMenu::Size));

    let width_text = match state.max_width {
        Some(width) => format!("{width}px"),
        None => "Unlimited".to_owned(),
    };
    let width_label: Cow<'static, str> = format!("Max width: {width_text}").into();
    let unlimited_label = foundation_i18n::text!(ctx, "Unlimited");
    let narrow_width = foundation_i18n::text!(ctx, "{width} px", width = 60);
    let compact_width = foundation_i18n::text!(ctx, "{width} px", width = 90);
    let medium_width = foundation_i18n::text!(ctx, "{width} px", width = 120);
    let wide_width = foundation_i18n::text!(ctx, "{width} px", width = 160);
    let width_entries = vec![
        menu_command::<SERVER>(
            "tabs-width-unlimited",
            "width-unlimited",
            unlimited_label,
            state.max_width.is_none(),
        ),
        menu_command::<SERVER>(
            "tabs-width-60",
            "width-60",
            narrow_width,
            state.max_width == Some(60),
        ),
        menu_command::<SERVER>(
            "tabs-width-90",
            "width-90",
            compact_width,
            state.max_width == Some(90),
        ),
        menu_command::<SERVER>(
            "tabs-width-120",
            "width-120",
            medium_width,
            state.max_width == Some(120),
        ),
        menu_command::<SERVER>(
            "tabs-width-160",
            "width-160",
            wide_width,
            state.max_width == Some(160),
        ),
    ];
    let width_menu = Menu::new(
        "tabs-max-width-wrap",
        width_label.clone(),
        button::<SERVER>("tabs-max-width".into(), "menu-width", width_label)
            .with_utility_classes("kit-tabs-tool-btn joined-center selected-face"),
        width_entries,
    )
    .with_container_spacing("0")
    .with_popup_id("tabs-width-menu")
    .with_popup_anchor("tabs-max-width")
    .with_popup_placement(MenuPopupPlacement::Dropdown)
    .with_popup_classes("kit-tabs-menu")
    .render(state.open_menu == Some(ToolbarMenu::Width));

    let options_label = foundation_i18n::text!(ctx, "Options");
    let show_more_label = foundation_i18n::text!(ctx, "Show More");
    let options_entries = vec![menu_command::<SERVER>(
        "tabs-show-more",
        "show-more",
        show_more_label,
        state.show_more,
    )];
    let options_menu = Menu::new(
        "tabs-options-wrap",
        options_label.clone(),
        button::<SERVER>("tabs-options".into(), "menu-options", options_label)
            .with_utility_classes("kit-tabs-tool-btn joined-right selected-face"),
        options_entries,
    )
    .with_container_spacing("0")
    .with_popup_id("tabs-options-menu")
    .with_popup_anchor("tabs-options")
    .with_popup_placement(MenuPopupPlacement::Dropdown)
    .with_popup_classes("kit-tabs-menu")
    .render(state.open_menu == Some(ToolbarMenu::Options));

    foundation_ui_runtime::html! {
        <Stack id="tabs-toolbar" class="kit-tabs-toolbar" axis="horizontal" spacing="0">
            {size_menu}{width_menu}{options_menu}
        </Stack>
    }
}

fn gallery<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let sections = [
        (foundation_i18n::text!(ctx, "Tabs"), None),
        (foundation_i18n::text!(ctx, "Underline Tabs"), None),
        (foundation_i18n::text!(ctx, "Pill Tabs"), None),
        (foundation_i18n::text!(ctx, "Outline Tabs"), None),
        (foundation_i18n::text!(ctx, "Segmented Tabs"), None),
        (foundation_i18n::text!(ctx, "Folder Tabs"), None),
        (
            foundation_i18n::text!(ctx, "Dynamic Tabs"),
            Some(foundation_i18n::text!(
                ctx,
                "Tabs can be added, removed, and composed with prefix and suffix content. Right-click a tab to close it, the others, or those to its right. Drag a tab onto another to move it before or after that tab."
            )),
        ),
        (
            foundation_i18n::text!(ctx, "Filling Space"),
            Some(foundation_i18n::text!(
                ctx,
                "Segmented tabs can share the available width equally."
            )),
        ),
    ];
    let examples = state
        .rows
        .iter()
        .zip(sections)
        .map(|(row, (title, description))| row.render::<SERVER>(state, ctx, title, description))
        .collect::<Vec<_>>();
    let bar = toolbar::<SERVER>(state, ctx);
    foundation_ui_runtime::html! {
        <Stack class="kit-tabs-page" spacing="10">
            {bar}
            <Stack class="kit-tabs-sections" spacing="34">
                {examples}
            </Stack>
        </Stack>
    }
}

fn arrow_right_marks() -> Vec<DrawingMark> {
    vec![DrawingMark {
        name: "arrow-right".to_owned(),
        color: 0x5252_5BFF,
        stroke_width: 0.083,
        commands: vec![
            DrawingCommand::Move([0.208, 0.5]),
            DrawingCommand::Line([0.792, 0.5]),
            DrawingCommand::Move([0.5, 0.208]),
            DrawingCommand::Line([0.792, 0.5]),
            DrawingCommand::Line([0.5, 0.792]),
        ],
    }]
}

fn selection_text(state: &State, ctx: &Ctx) -> Cow<'static, str> {
    match state.selected {
        "overview" => foundation_i18n::text!(ctx, "Overview is selected"),
        _ => foundation_i18n::text!(ctx, "Details is selected"),
    }
}

pub(super) fn preview<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let overview = tab::<SERVER>(OVERVIEW, foundation_i18n::text!(ctx, "Overview"))
        .render("overview", state.selected == "overview");
    let details = tab::<SERVER>(DETAILS, foundation_i18n::text!(ctx, "Details"))
        .render("details", state.selected == "details");
    let strip = Tab::render_strip(
        "tabs-strip-sample",
        "explorer-preview-tab-row",
        "12",
        vec![overview, details],
    );
    let selected = selection_text(state, ctx);
    foundation_ui_runtime::html! {
        <Stack id="tabs-sample" align="start" spacing="8">
            {strip}
            <Text id={SELECTED}>{selected}</Text>
        </Stack>
    }
}

pub(super) fn render<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let examples = gallery::<SERVER>(state, ctx);
    let overview_label = foundation_i18n::text!(ctx, "Overview");
    let details_label = foundation_i18n::text!(ctx, "Details");
    let choices = [
        NavigationTab::new("overview", tab::<SERVER>(OVERVIEW, overview_label)),
        NavigationTab::new("details", tab::<SERVER>(DETAILS, details_label)),
        NavigationTab::new(
            "profile",
            tab::<SERVER>("tabs-profile", foundation_i18n::text!(ctx, "Profile")),
        )
        .with_enabled(false),
    ];
    let action = if SERVER {
        typed_action_reference::<ServerSelect, String>()
    } else {
        typed_action_reference::<LocalSelect, String>()
    };
    let more =
        Button::new(MORE, foundation_i18n::text!(ctx, "More"), action.clone()).with_value("more");
    let reset =
        Button::new(RESET, foundation_i18n::text!(ctx, "Reset"), action).with_value("reset");
    let more = if SERVER {
        more.with_action_state()
    } else {
        more
    };
    let reset = if SERVER {
        reset.with_action_state()
    } else {
        reset
    }
    .render(true);
    let sample = Tabs::new("tabs-strip-sample", state.selected).render_responsive(
        &choices,
        1,
        (&more, state.more),
    );
    let selected = selection_text(state, ctx);
    let count = foundation_i18n::text!(ctx, "Tab changes: {count}", count = state.selections);
    foundation_ui_runtime::html! {
        <Stack id="tabs-sample" spacing="12">
            {examples}
            {sample}
            <Text id={SELECTED}>{selected}</Text>
            <Text id={COUNT}>{count}</Text>
            {reset}
        </Stack>
    }
}

fn select<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Tabs")?;
        let selected = match event.input_value.as_str() {
            "overview" if site.owns(document, OVERVIEW, event) => "overview",
            "details" if site.owns(document, DETAILS, event) => "details",
            "more" if site.owns(document, MORE, event) => {
                document.panel_state.tabs.more = !document.panel_state.tabs.more;
                return site.replace::<SERVER>(ctx, document, "Tabs");
            }
            "reset" if site.owns(document, RESET, event) => {
                *document.panel_state.tabs = State::default();
                return site.replace::<SERVER>(ctx, document, "Tabs");
            }
            "menu-size" if site.owns(document, "tabs-size", event) => {
                let state = &mut document.panel_state.tabs;
                state.open_menu =
                    (state.open_menu != Some(ToolbarMenu::Size)).then_some(ToolbarMenu::Size);
                return site.replace::<SERVER>(ctx, document, "Tabs");
            }
            "menu-width" if site.owns(document, "tabs-max-width", event) => {
                let state = &mut document.panel_state.tabs;
                state.open_menu =
                    (state.open_menu != Some(ToolbarMenu::Width)).then_some(ToolbarMenu::Width);
                return site.replace::<SERVER>(ctx, document, "Tabs");
            }
            "menu-options" if site.owns(document, "tabs-options", event) => {
                let state = &mut document.panel_state.tabs;
                state.open_menu = (state.open_menu != Some(ToolbarMenu::Options))
                    .then_some(ToolbarMenu::Options);
                return site.replace::<SERVER>(ctx, document, "Tabs");
            }
            value if site.owns(document, &format!("tabs-{value}"), event) => {
                let state = &mut document.panel_state.tabs;
                match value {
                    "size-xsmall" => state.size = TabSize::XSmall,
                    "size-small" => state.size = TabSize::Small,
                    "size-medium" => state.size = TabSize::Medium,
                    "size-large" => state.size = TabSize::Large,
                    "width-60" => state.max_width = Some(60),
                    "width-90" => state.max_width = Some(90),
                    "width-120" => state.max_width = Some(120),
                    "width-160" => state.max_width = Some(160),
                    "width-unlimited" => state.max_width = None,
                    "show-more" => state.show_more = !state.show_more,
                    _ => return Err(input_error("Select an available tab option")),
                }
                state.open_menu = None;
                for row in &mut state.rows {
                    row.more = false;
                }
                return site.replace::<SERVER>(ctx, document, "Tabs");
            }
            value => {
                for index in 0..document.panel_state.tabs.rows.len() {
                    let mut row = document.panel_state.tabs.rows[index].clone();
                    if row.apply(value, |name| site.owns(document, name, event)) {
                        if row.name != "dynamic" && value != "more" {
                            let Some(position) = row.keys.iter().position(|key| key == value)
                            else {
                                return Err(input_error("Select a visible tab"));
                            };
                            for peer in &mut document.panel_state.tabs.rows {
                                if peer.name != "dynamic" {
                                    peer.selected = peer.keys.get(position).cloned();
                                    peer.more = false;
                                }
                            }
                        }
                        document.panel_state.tabs.open_menu = None;
                        document.panel_state.tabs.rows[index] = row;
                        return site.replace::<SERVER>(ctx, document, "Tabs");
                    }
                }
                return Err(input_error("Select a mounted tab"));
            }
        };
        let state = &mut document.panel_state.tabs;
        state.open_menu = None;
        if state.selected != selected {
            state.selected = selected;
            state.selections = state.selections.saturating_add(1);
        }
        if state.more {
            state.more = false;
            return site.replace::<SERVER>(ctx, document, "Tabs");
        }
        site.refresh::<SERVER>(ctx, document, "Tabs", &[OVERVIEW, DETAILS, SELECTED, COUNT])
    })?
}

struct LocalSelect;
struct ServerSelect;

#[foundation_ui_runtime::view_defaults(name = "select_explorer_tab")]
impl RenderPlatform for LocalSelect {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        select::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerSelect {
    type State = String;
    type Input = String;
    const NAME: &'static str = "select_explorer_tab";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        select::<true, _>(ctx, &event.state, &event)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerSelect)
    } else {
        actions.register(LocalSelect)
    }
}
