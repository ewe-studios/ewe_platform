//! Change the selected item with the public Tab component.

use std::borrow::Cow;

use foundation_context::Ctx;
use foundation_ui::components::{
    menus::{Menu, MenuCommand, MenuEntry},
    navigation::{NavigationTab, Tabs},
    visuals::{DrawingCommand, DrawingMark, Icon},
    Button, Tab,
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use super::Site;
use foundation_ui::shared::tabs::{TabSize, TabStyle, TAB_SCROLL_CLASS};

use crate::document::{input_error, with_state};

const OVERVIEW: &str = "tabs-overview";
const DETAILS: &str = "tabs-details";
const SELECTED: &str = "tabs-selected";
const COUNT: &str = "tabs-selection-count";
const MORE: &str = "tabs-more";
const RESET: &str = "tabs-reset";

#[derive(Debug)]
pub(super) struct State {
    selected: &'static str,
    selections: usize,
    more: bool,
    rows: [Row; 8],
    size: TabSize,
    max_width: Option<u16>,
    show_more: bool,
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

fn glyph(id: String, key: &str) -> Html {
    use DrawingCommand::{Line as L, Move as M};
    let commands = match key {
        "calendar" => vec![
            M([0.2, 0.25]),
            L([0.8, 0.25]),
            L([0.8, 0.8]),
            L([0.2, 0.8]),
            L([0.2, 0.25]),
            M([0.2, 0.42]),
            L([0.8, 0.42]),
            M([0.35, 0.15]),
            L([0.35, 0.33]),
            M([0.65, 0.15]),
            L([0.65, 0.33]),
        ],
        "map" => vec![
            M([0.12, 0.26]),
            L([0.36, 0.15]),
            L([0.64, 0.26]),
            L([0.88, 0.15]),
            L([0.88, 0.74]),
            L([0.64, 0.85]),
            L([0.36, 0.74]),
            L([0.12, 0.85]),
            L([0.12, 0.26]),
            M([0.36, 0.15]),
            L([0.36, 0.74]),
            M([0.64, 0.26]),
            L([0.64, 0.85]),
        ],
        "bot" => vec![
            M([0.2, 0.32]),
            L([0.8, 0.32]),
            L([0.8, 0.8]),
            L([0.2, 0.8]),
            L([0.2, 0.32]),
            M([0.5, 0.32]),
            L([0.5, 0.14]),
            M([0.37, 0.49]),
            L([0.37, 0.63]),
            M([0.63, 0.49]),
            L([0.63, 0.63]),
        ],
        "inbox" => vec![
            M([0.1, 0.6]),
            L([0.25, 0.25]),
            L([0.75, 0.25]),
            L([0.9, 0.6]),
            L([0.9, 0.8]),
            L([0.1, 0.8]),
            L([0.1, 0.6]),
            L([0.35, 0.6]),
            L([0.4, 0.68]),
            L([0.6, 0.68]),
            L([0.65, 0.6]),
            L([0.9, 0.6]),
        ],
        _ => vec![
            M([0.15, 0.2]),
            L([0.5, 0.28]),
            L([0.85, 0.2]),
            L([0.85, 0.72]),
            L([0.5, 0.8]),
            L([0.15, 0.72]),
            L([0.15, 0.2]),
            M([0.5, 0.28]),
            L([0.5, 0.8]),
        ],
    };
    Icon::new(id, "")
        .render_inline(vec![DrawingMark {
            name: key.to_owned(),
            color: 0x6875_88FF,
            stroke_width: 0.065,
            commands,
        }])
        .expect("Use finite icon geometry")
}

impl Row {
    fn choice<const SERVER: bool>(&self, key: &str, state: &State, ctx: &Ctx) -> Tab {
        let label = self.label(key, ctx);
        let mut item = tab::<SERVER>(self.id(key), label.clone())
            .with_style(self.style)
            .with_size(state.size);
        if matches!(key, "bot" | "map" | "calendar") {
            return item.with_content(glyph(self.id(&format!("{key}-glyph")), key));
        }
        if let Some(width) = state.max_width {
            item = item.with_max_width(width);
        }
        match self.name {
            "fill" => item.with_equal_width(),
            "folder" | "dynamic" => {
                let dynamic = self.name == "dynamic";
                let book = dynamic.then(|| glyph(self.id(&format!("book-{key}")), "book"));
                let close = self.id(&format!("close-{key}"));
                let face = foundation_ui_runtime::html! {
                    <Stack axis="horizontal" spacing="4">{book}<Text>{label}</Text><Text id={close}>"×"</Text></Stack>
                };
                if dynamic {
                    item = item.with_editing();
                }
                item.with_content(face)
            }
            _ => item,
        }
    }

    fn tools<const SERVER: bool>(&self, ctx: &Ctx) -> Html {
        let add = button::<SERVER>(
            self.id("add"),
            "add",
            foundation_i18n::text!(ctx, "Add Tab"),
        );
        let remove = button::<SERVER>(
            self.id("remove"),
            "remove",
            foundation_i18n::text!(ctx, "Remove Last"),
        )
        .render(self.keys.len() > 1);
        let add = add.render(true);
        foundation_ui_runtime::html! {<Stack axis="horizontal" spacing="4">{add}{remove}</Stack>}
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
                    .with_enabled(enabled);
                MenuEntry::Command(if SERVER {
                    command.with_action_state()
                } else {
                    command
                })
            })
            .collect();
        let title = self.label(&self.keys[index], ctx);
        let trigger = button::<SERVER>(self.id("menu"), "menu", title.clone());
        Some(Menu::new(self.id("commands"), title, trigger, entries).render(true))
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
                button::<SERVER>(self.id("more"), "more", foundation_i18n::text!(ctx, "More"));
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
                self.choice::<SERVER>(key, state, ctx).render_enabled(
                    key.clone(),
                    selected == key.as_str(),
                    self.enabled(key),
                )
            })
            .collect::<Vec<_>>();
        let classes = if self.name == "fill" {
            "tabs-strip tab-fill-strip".to_owned()
        } else {
            format!("tabs-strip {TAB_SCROLL_CLASS}")
        };
        foundation_ui_runtime::html! {<SegmentedControl id={name} class={classes} axis="horizontal" spacing="2">{choices}</SegmentedControl>}
    }

    fn render<const SERVER: bool>(
        &self,
        state: &State,
        ctx: &Ctx,
        title: Cow<'static, str>,
    ) -> Html {
        let title_id = self.id("title");
        let strip = self.strip::<SERVER>(state, ctx);
        let menu = self.menu::<SERVER>(ctx);
        let tools = (self.name == "dynamic").then(|| self.tools::<SERVER>(ctx));
        let strip = match self.name {
            "standard" => {
                let inbox = glyph(self.id("inbox"), "inbox");
                foundation_ui_runtime::html! {
                    <Stack axis="horizontal" align="center" spacing="5">
                        <Text id="tabs-standard-previous">"←"</Text><Text id="tabs-standard-next">"→"</Text>
                        {strip}{inbox}<Text id="tabs-standard-ellipsis">"…"</Text>
                    </Stack>
                }
            }
            "folder" => foundation_ui_runtime::html! {
                <Stack axis="horizontal" align="center" spacing="4">{strip}<Text id="tabs-folder-add">"+"</Text></Stack>
            },
            _ => strip,
        };
        foundation_ui_runtime::html! {<Stack spacing="8"><Text id={title_id}>{title}</Text>{tools}{strip}{menu}</Stack>}
    }
}

fn gallery<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let titles = [
        foundation_i18n::text!(ctx, "Tabs"),
        foundation_i18n::text!(ctx, "Underline Tabs"),
        foundation_i18n::text!(ctx, "Pill Tabs"),
        foundation_i18n::text!(ctx, "Outline Tabs"),
        foundation_i18n::text!(ctx, "Segmented Tabs"),
        foundation_i18n::text!(ctx, "Folder Tabs"),
        foundation_i18n::text!(ctx, "Dynamic Tabs"),
        foundation_i18n::text!(ctx, "Filling Space"),
    ];
    let examples = state
        .rows
        .iter()
        .zip(titles)
        .map(|(row, title)| row.render::<SERVER>(state, ctx, title))
        .collect::<Vec<_>>();
    let options = [
        (
            "size-xsmall",
            foundation_i18n::text!(ctx, "XSmall"),
            state.size == TabSize::XSmall,
        ),
        (
            "size-small",
            foundation_i18n::text!(ctx, "Small"),
            state.size == TabSize::Small,
        ),
        (
            "size-medium",
            foundation_i18n::text!(ctx, "Medium"),
            state.size == TabSize::Medium,
        ),
        (
            "size-large",
            foundation_i18n::text!(ctx, "Large"),
            state.size == TabSize::Large,
        ),
        (
            "width-60",
            foundation_i18n::text!(ctx, "{width} px", width = 60),
            state.max_width == Some(60),
        ),
        (
            "width-90",
            foundation_i18n::text!(ctx, "{width} px", width = 90),
            state.max_width == Some(90),
        ),
        (
            "width-120",
            foundation_i18n::text!(ctx, "{width} px", width = 120),
            state.max_width == Some(120),
        ),
        (
            "width-160",
            foundation_i18n::text!(ctx, "{width} px", width = 160),
            state.max_width == Some(160),
        ),
        (
            "width-unlimited",
            foundation_i18n::text!(ctx, "Unlimited"),
            state.max_width.is_none(),
        ),
        (
            "show-more",
            foundation_i18n::text!(ctx, "Show More"),
            state.show_more,
        ),
    ];
    let options = options
        .into_iter()
        .map(|(key, label, selected)| {
            button::<SERVER>(format!("tabs-{key}"), key, label)
                .with_selected(selected)
                .render(true)
        })
        .collect::<Vec<_>>();
    foundation_ui_runtime::html! {<Stack spacing="20"><Stack class="explorer-wrapping-row" axis="horizontal" spacing="6">{options}</Stack>{examples}</Stack>}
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
    let selected = selection_text(state, ctx);
    foundation_ui_runtime::html! {
        <Stack id="tabs-sample" align="start" spacing="8">
            <SegmentedControl id="tabs-strip-sample" class="tabs-strip explorer-preview-tab-row" axis="horizontal" spacing="12">
                {overview}{details}
            </SegmentedControl>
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
                        document.panel_state.tabs.rows[index] = row;
                        return site.replace::<SERVER>(ctx, document, "Tabs");
                    }
                }
                return Err(input_error("Select a mounted tab"));
            }
        };
        let state = &mut document.panel_state.tabs;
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
