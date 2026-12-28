//! Render the `List` Kit parity gallery with grouped companies, search, lazy load, and drag reordering.

use std::num::{NonZeroU32, NonZeroUsize};

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use crate::{
    components::{
        collections::{ListCompany, SectionedListClasses, SectionedListState},
        menus::{Menu, MenuCheckSide, MenuCommand, MenuEntry, MenuIcons, MenuPopupPlacement},
        Button, InputGroup, TextInput,
    },
    shared::rows::VirtualListViewport,
    stories::explorer::{
        catalog::replace_sample_target,
        document::{input_error, with_state, Document},
        panels::{sample_actions, Site},
    },
};

use super::Samples;

const ROW_HEIGHT: NonZeroU32 = NonZeroU32::new(36).unwrap();
const VIEWPORT_LIMIT: NonZeroUsize = NonZeroUsize::new(64).unwrap();
const VIEWPORT_ID: &str = "list-rows";

/// Optional deterministic fixture seed stored in `Ctx` for acceptance tests.
#[derive(Clone, Debug)]
pub struct ListSeed {
    /// Source records to populate into the list.
    pub records: Vec<ListCompany>,
    /// Section indices kept suppressed even when they contain records.
    pub suppressed_sections: Vec<usize>,
    /// Optional custom batch appended on lazy load.
    pub lazy_batches: Vec<Vec<ListCompany>>,
    /// Optional custom updates applied on initial quote refresh.
    pub refresh_updates: Option<Vec<(String, f64, f64)>>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum MenuOpen {
    #[default]
    None,
    GoTo,
    Options,
}

/// Interactive state for the desktop `List` gallery.
#[derive(Debug)]
pub(in super::super) struct Gallery {
    list: SectionedListState,
    menu: MenuOpen,
    lazy_batches: Vec<Vec<ListCompany>>,
    refresh_updates: Option<Vec<(String, f64, f64)>>,
    legacy_row: Option<usize>,
}

impl Default for Gallery {
    fn default() -> Self {
        Self::from_seed(None)
    }
}

struct LocalList;
struct ServerList;

#[foundation_ui_runtime::view_defaults(name = "change_explorer_list_gallery")]
impl RenderPlatform for LocalList {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "List gallery actions update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        handle::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerList {
    type State = String;
    type Input = String;
    const NAME: &'static str = "change_explorer_list_gallery";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "List gallery actions update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        handle::<true, _>(ctx, &event.state, &event)
    }
}

pub(in super::super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerList)
    } else {
        actions.register(LocalList)
    }
}

fn action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerList, String>()
    } else {
        typed_action_reference::<LocalList, String>()
    }
}

const REFERENCE_RECORDS: &[(usize, &str, &str, f64, f64)] = &[
    (0, "Hidden A", "Hidden Alpha", 10.00, 0.00),
    (
        1,
        "Staffing and Recruiting",
        "Feeney and Hartmann Group",
        951.77,
        -11.12,
    ),
    (1, "Staffing and Recruiting", "Veum Group", 66.80, 31.78),
    (2, "Hidden B", "Hidden Bravo", 20.00, 0.00),
    (3, "Hidden C", "Hidden Charlie", 30.00, 0.00),
    (
        4,
        "Commercial Real Estate",
        "Brekke and Witting Group",
        743.29,
        -16.81,
    ),
    (
        5,
        "Program Development",
        "Rippin and Yost and Sons",
        240.26,
        30.28,
    ),
    (6, "Fine Art", "Littel and Harris Group", 451.83, -49.87),
    (7, "Printing", "Ortiz Inc", 325.11, -66.98),
    (7, "Printing", "Hand and Rippin LLC", 724.78, -94.14),
    (7, "Printing", "Stiedemann LLC", 548.54, -71.94),
    (
        8,
        "Education Management",
        "Marks and Morar Inc",
        696.07,
        11.70,
    ),
    (
        8,
        "Education Management",
        "Considine and Gleason and Sons",
        361.33,
        -13.51,
    ),
    (
        9,
        "Higher Education",
        "Ryan and Mante and Sons",
        309.06,
        -20.46,
    ),
    (
        10,
        "Writing and Editing",
        "McDermott and Hessel Inc",
        452.60,
        15.42,
    ),
    (10, "Writing and Editing", "Veum Group", 40.19, 29.78),
    (
        10,
        "Writing and Editing",
        "D'Amore and Gerlach and Sons",
        855.77,
        17.33,
    ),
    (11, "Chemicals", "Lockman LLC", 799.58, 20.85),
];

fn kit_default_records() -> Vec<ListCompany> {
    let mut records: Vec<ListCompany> = REFERENCE_RECORDS
        .iter()
        .enumerate()
        .map(|(idx, &(sec, ind, name, price, chg))| {
            ListCompany::from_percent(format!("company-{idx}"), sec, ind, name, price, chg)
        })
        .collect();

    let extra_industries = [
        (11, "Chemicals"),
        (12, "Computer Software"),
        (13, "Financial Services"),
        (14, "Biotechnology"),
        (15, "Hospitality"),
        (16, "Telecommunications"),
        (17, "Retail"),
        (18, "Logistics"),
    ];
    for idx in records.len()..100 {
        let (sec, ind) = extra_industries[(idx - 18) % extra_industries.len()];
        let offset = u32::try_from((idx * 37) % 700).unwrap_or(0);
        let price = 120.0 + f64::from(offset) + 0.45;
        let chg = if idx % 3 == 0 {
            14.25
        } else if idx % 3 == 1 {
            -8.40
        } else {
            0.0
        };
        records.push(ListCompany::from_percent(
            format!("company-{idx}"),
            sec,
            ind,
            format!("Northwind Holding {idx}"),
            price,
            chg,
        ));
    }
    records
}

enum ListIntent<'a> {
    Viewport,
    Search,
    ClearSearch,
    LazyStep,
    RefreshStep,
    ClearRightClick,
    Drop(&'a str, &'a str, bool),
    Context(&'a str),
    Key(&'a str),
    Select(&'a str),
    Menu(&'a str),
}

fn resolve_intent<'a, T>(
    document: &Document,
    site: Site,
    event: &'a Interaction<T>,
) -> Result<Option<ListIntent<'a>>, ErrorTrace<ActionError>> {
    let command = event.input_value.as_str();
    if event.event_name == "viewport" && site.owns(document, VIEWPORT_ID, event) {
        return Ok(Some(ListIntent::Viewport));
    }
    if matches!(event.event_name.as_str(), "change" | "submit")
        && site.owns(document, "list-search", event)
    {
        return Ok(Some(ListIntent::Search));
    }
    if !matches!(event.event_name.as_str(), "tap" | "click") {
        return Err(input_error("Activate a List control"));
    }
    if command == "list-search" && site.owns(document, "list-search-clear", event) {
        return Ok(Some(ListIntent::ClearSearch));
    }
    if command == "lazy-step" && site.owns(document, "list-lazy-timer-step", event) {
        return Ok(Some(ListIntent::LazyStep));
    }
    if command == "refresh-step" && site.owns(document, "list-refresh-step", event) {
        return Ok(Some(ListIntent::RefreshStep));
    }
    if command == "clear-right-click" && site.owns(document, "list-outside-clear", event) {
        return Ok(Some(ListIntent::ClearRightClick));
    }
    if let Some(rest) = command.strip_prefix("drop:") {
        if let Some((pos, after_pos)) = rest.split_once(':') {
            if let Some((dragged, target)) = after_pos
                .strip_prefix("row:")
                .and_then(|value| value.split_once(":row:"))
            {
                if site.owns(document, &format!("list-row-{target}"), event) {
                    return Ok(Some(ListIntent::Drop(dragged, target, pos == "after")));
                }
            }
        }
        return Ok(None);
    }
    if let Some(id) = command.strip_prefix("context:row:") {
        return Ok(site
            .owns(document, &format!("list-row-{id}"), event)
            .then_some(ListIntent::Context(id)));
    }
    if matches!(
        command,
        "key:up" | "key:down" | "key:escape" | "key:confirm"
    ) {
        return Ok(Some(ListIntent::Key(command)));
    }
    if let Some(id) = command.strip_prefix("row:") {
        return Ok(site
            .owns(document, &format!("list-row-{id}"), event)
            .then_some(ListIntent::Select(id)));
    }
    let menu_owned = match command {
        "menu-goto" => site.owns(document, "list-goto", event),
        "menu-options" => site.owns(document, "list-options", event),
        "go-top" => site.owns(document, "list-goto-top", event),
        "go-selected" => site.owns(document, "list-goto-selected", event),
        "go-section-5-row-1" => site.owns(document, "list-goto-section-5-row-1", event),
        "go-bottom" => site.owns(document, "list-goto-bottom", event),
        "opt-selectable" => site.owns(document, "list-opt-selectable", event),
        "opt-searchable" => site.owns(document, "list-opt-searchable", event),
        "opt-loading" => site.owns(document, "list-opt-loading", event),
        "opt-lazy-load" => site.owns(document, "list-opt-lazy-load", event),
        "opt-draggable" => site.owns(document, "list-opt-draggable", event),
        _ => false,
    };
    Ok(menu_owned.then_some(ListIntent::Menu(command)))
}

fn handle<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "List")?;
        let seed = ctx.inner().get::<ListSeed>();
        let Some(intent) = resolve_intent(document, site, event)? else {
            return Err(input_error("Activate a mounted List control"));
        };
        let gallery = document
            .panel_state
            .collections
            .list_gallery
            .get_or_insert_with(|| Gallery::from_seed(seed.as_deref()));

        match intent {
            ListIntent::Viewport => {
                let range: VirtualListViewport = event
                    .input_value
                    .parse()
                    .map_err(|_| input_error("Read a valid list range"))?;
                if !gallery.list.update_viewport(range) {
                    return Ok(());
                }
            }
            ListIntent::Search => gallery.list.set_query(&event.input_value),
            ListIntent::ClearSearch => gallery.list.clear_search(),
            ListIntent::LazyStep => gallery.complete_lazy_step(),
            ListIntent::RefreshStep => {
                gallery.complete_refresh_step();
                replace_sample_target::<SERVER>(ctx, document, "List", site, "list-frame")?;
                return replace_sample_target::<SERVER>(
                    ctx,
                    document,
                    "List",
                    site,
                    "list-refresh-slot",
                );
            }
            ListIntent::ClearRightClick => gallery.list.clear_right_click(),
            ListIntent::Drop(dragged, target, after) => {
                gallery.list.move_row(dragged, target, after);
            }
            ListIntent::Context(id) => {
                gallery.list.right_click_row(id);
            }
            ListIntent::Key(cmd) => gallery.apply_key(cmd),
            ListIntent::Select(id) => {
                gallery.menu = MenuOpen::None;
                gallery.list.select_row(id);
            }
            ListIntent::Menu(cmd) => gallery.apply_menu_command(cmd)?,
        }
        site.replace::<SERVER>(ctx, document, "List")
    })?
}

impl Gallery {
    pub(in super::super) fn from_seed(seed: Option<&ListSeed>) -> Self {
        let (records, suppressed, lazy_batches, refresh_updates) = if let Some(seed) = seed {
            (
                seed.records.clone(),
                seed.suppressed_sections.clone(),
                seed.lazy_batches.clone(),
                seed.refresh_updates.clone(),
            )
        } else {
            (kit_default_records(), vec![0, 2, 3], Vec::new(), None)
        };
        let act = action::<false>();
        let mut list = SectionedListState::new(
            VIEWPORT_ID,
            records,
            suppressed,
            VIEWPORT_LIMIT,
            ROW_HEIGHT,
        )
        .with_actions(act.clone(), act.clone(), act);
        list.cancel_selection();
        Self {
            list,
            menu: MenuOpen::None,
            lazy_batches,
            refresh_updates,
            legacy_row: None,
        }
    }

    pub(in super::super) fn apply_legacy(&mut self, command: &str) -> bool {
        match command {
            "go-to" => {
                self.legacy_row = Some(50);
                true
            }
            "reset" => {
                *self = Self::default();
                true
            }
            _ => false,
        }
    }

    fn apply_key(&mut self, command: &str) {
        self.menu = MenuOpen::None;
        match command {
            "key:up" => {
                self.list.step_selection(false);
            }
            "key:down" => {
                self.list.step_selection(true);
            }
            "key:escape" => {
                self.list.cancel_selection();
            }
            "key:confirm" => {
                self.list.confirm_selection();
            }
            _ => {}
        }
    }

    fn complete_lazy_step(&mut self) {
        if let Some(next_batch) = (!self.lazy_batches.is_empty()).then(|| self.lazy_batches.remove(0))
        {
            self.list.apply_lazy_batch(next_batch);
        } else {
            self.list.complete_default_lazy_load();
        }
    }

    fn complete_refresh_step(&mut self) {
        if let Some(updates) = self.refresh_updates.as_deref() {
            self.list.apply_quote_refresh(updates);
        } else {
            self.list.complete_initial_refresh();
        }
    }

    fn apply_menu_command(&mut self, command: &str) -> Result<(), ErrorTrace<ActionError>> {
        match command {
            "menu-goto" => {
                self.menu = if self.menu == MenuOpen::GoTo {
                    MenuOpen::None
                } else {
                    MenuOpen::GoTo
                };
            }
            "menu-options" => {
                self.menu = if self.menu == MenuOpen::Options {
                    MenuOpen::None
                } else {
                    MenuOpen::Options
                };
            }
            "go-top" => {
                self.menu = MenuOpen::None;
                self.list.go_top();
            }
            "go-selected" => {
                self.menu = MenuOpen::None;
                self.list.go_selected();
            }
            "go-section-5-row-1" => {
                self.menu = MenuOpen::None;
                self.list.go_section_row(5, 1);
            }
            "go-bottom" => {
                self.menu = MenuOpen::None;
                self.list.go_bottom();
            }
            "opt-selectable" => {
                self.menu = MenuOpen::None;
                self.list.toggle_option("selectable");
            }
            "opt-searchable" => {
                self.menu = MenuOpen::None;
                self.list.toggle_option("searchable");
            }
            "opt-loading" => {
                self.menu = MenuOpen::None;
                self.list.toggle_option("loading");
            }
            "opt-lazy-load" => {
                self.menu = MenuOpen::None;
                self.list.toggle_option("lazy-load");
            }
            "opt-draggable" => {
                self.menu = MenuOpen::None;
                self.list.toggle_option("draggable");
            }
            _ => return Err(input_error("Choose a named List menu command")),
        }
        Ok(())
    }

    pub(in super::super) fn render<const SERVER: bool>(&self, ctx: &Ctx) -> Html {
        let act = action::<SERVER>();
        let toolbar = self.render_toolbar::<SERVER>(&act);
        let search = self.render_search::<SERVER>(&act);

        let mut list_state = self.list.clone();
        list_state.set_actions(act.clone(), act.clone(), act.clone());
        let list_body = list_state.render(
            "list",
            "/explorer-media/folder.svg",
            "/explorer-media/inbox.svg",
            &SectionedListClasses {
                viewport: "kit-list-scroll",
                header: "kit-list-section-header",
                header_icon: "kit-list-folder-icon",
                header_title: "kit-list-section-title",
                row: "kit-list-row",
                row_selected: "kit-list-row-selected selected-face",
                row_secondary: "kit-list-row-secondary",
                row_inner: "kit-list-row-inner",
                row_name: "kit-list-row-name",
                row_price: "kit-list-row-price",
                change_gain: "kit-list-change-gain",
                change_loss: "kit-list-change-loss",
                change_flat: "kit-list-change-flat",
                footer: "kit-list-section-footer",
                empty_box: "kit-list-empty-box",
                empty_icon: "kit-list-empty-icon",
                loading_row: "kit-list-loading-row",
                loading_bar_long: "kit-list-loading-bar-long",
                loading_bar_short: "kit-list-loading-bar-short",
            },
            SERVER,
        );

        let lazy_timer = self.list.is_lazy_load_pending().then(|| {
            let step = Button::new("list-lazy-timer-step", "Load next batch", act.clone())
                .with_value("lazy-step")
                .with_utility_classes("progress-step skip-tab");
            let step = if SERVER { step.with_action_state() } else { step }.render(true);
            foundation_ui_runtime::html! {
                <Stack id={format!("list-lazy-clock-{}", self.list.source_len())} class="progress-interval-ms-1000 kit-combo-commands">
                    {step}
                </Stack>
            }
        });

        let refresh_clock = (!self.list.is_refreshed()).then(|| {
            let step = Button::new("list-refresh-step", "Refresh quotes", act.clone())
                .with_value("refresh-step")
                .with_utility_classes("progress-step skip-tab");
            let step = if SERVER { step.with_action_state() } else { step }.render(true);
            foundation_ui_runtime::html! {
                <Stack id="list-refresh-clock" class="progress-interval-ms-1000 kit-combo-commands">
                    {step}
                </Stack>
            }
        });

        let clear_right = Button::new("list-outside-clear", "Clear secondary highlight", act)
            .with_value("clear-right-click")
            .with_utility_classes("skip-tab");
        let clear_right = if SERVER {
            clear_right.with_action_state()
        } else {
            clear_right
        }
        .render(true);

        let legacy = self.render_legacy_controls::<SERVER>(ctx);

        foundation_ui_runtime::html! {
            <Stack id="list-gallery" class="example-block kit-list-page" spacing="16">
                {toolbar}
                <Stack id="list-frame" class="kit-list-frame" spacing="0">
                    {search}
                    {list_body}
                </Stack>
                {lazy_timer}
                <Stack id="list-refresh-slot" class="kit-combo-commands">
                    {refresh_clock}
                </Stack>
                <Stack id="list-helper-controls" class="kit-combo-commands">
                    {clear_right}
                </Stack>
                {legacy}
            </Stack>
        }
    }

    fn render_search<const SERVER: bool>(&self, act: &str) -> Option<Html> {
        self.list.options().searchable.then(|| {
            let mut field = TextInput::new("list-search", "Search...")
                .with_placeholder("Search...")
                .with_change(act.to_owned())
                .with_submit(act.to_owned())
                .with_utility_classes("kit-list-search-input");
            if SERVER {
                field = field.with_action_state();
            }
            let mut group = InputGroup::new("list-search-group", field)
                .with_utility_classes("kit-list-search-box")
                .with_inline_start(InputGroup::addon_icon(
                    "list-search-icon",
                    "Search",
                    "/explorer-media/search.svg",
                    14,
                ));
            if !self.list.query().is_empty() {
                let clear = Button::new("list-search-clear", "Clear", act.to_owned())
                    .with_face("×")
                    .with_utility_classes("kit-empty-inline-clear");
                let clear = if SERVER { clear.with_action_state() } else { clear };
                group = group.with_clear_action(clear);
            }
            let input_row = group.render_frame(self.list.query().to_owned(), true);
            foundation_ui_runtime::html! {
                <Stack id="list-search-bar" class="kit-list-search-bar" spacing="0">
                    {input_row}
                    <Stack id="list-search-divider" class="kit-list-search-divider"/>
                </Stack>
            }
        })
    }

    fn render_toolbar<const SERVER: bool>(&self, act: &str) -> Html {
        let goto_trigger = Button::new("list-goto", "Go To", act.to_owned())
            .with_value("menu-goto")
            .with_utility_classes("kit-alert-trigger joined-left");
        let goto_trigger = if SERVER {
            goto_trigger.with_action_state()
        } else {
            goto_trigger
        };
        let goto_entries = vec![
            menu_cmd::<SERVER>("list-goto-top", "Top", act, "go-top", None),
            menu_cmd::<SERVER>(
                "list-goto-selected",
                "Selected",
                act,
                "go-selected",
                None,
            ),
            menu_cmd::<SERVER>(
                "list-goto-section-5-row-1",
                "Section 5, Row 1",
                act,
                "go-section-5-row-1",
                None,
            ),
            menu_cmd::<SERVER>("list-goto-bottom", "Bottom", act, "go-bottom", None),
        ];
        let goto_menu = Menu::new("list-goto-wrap", "Go To", goto_trigger, goto_entries)
            .with_rich_items(true)
            .with_icons(MenuIcons::from_root("/explorer-media"))
            .with_popup_id("list-goto-menu")
            .with_popup_anchor("list-goto")
            .with_popup_placement(MenuPopupPlacement::Dropdown)
            .with_popup_classes("kit-menu-popup kit-alert-menu")
            .render(self.menu == MenuOpen::GoTo);

        let opts = self.list.options();
        let options_trigger = Button::new("list-options", "Options", act.to_owned())
            .with_value("menu-options")
            .with_utility_classes("kit-alert-trigger joined-right");
        let options_trigger = if SERVER {
            options_trigger.with_action_state()
        } else {
            options_trigger
        };
        let options_entries = vec![
            menu_cmd::<SERVER>(
                "list-opt-selectable",
                "Selectable",
                act,
                "opt-selectable",
                Some(opts.selectable),
            ),
            menu_cmd::<SERVER>(
                "list-opt-searchable",
                "Searchable",
                act,
                "opt-searchable",
                Some(opts.searchable),
            ),
            menu_cmd::<SERVER>(
                "list-opt-loading",
                "Loading",
                act,
                "opt-loading",
                Some(opts.loading),
            ),
            menu_cmd::<SERVER>(
                "list-opt-lazy-load",
                "Lazy Load",
                act,
                "opt-lazy-load",
                Some(opts.lazy_load),
            ),
            menu_cmd::<SERVER>(
                "list-opt-draggable",
                "Draggable",
                act,
                "opt-draggable",
                Some(opts.draggable),
            ),
        ];
        let options_menu = Menu::new(
            "list-options-wrap",
            "Options",
            options_trigger,
            options_entries,
        )
        .with_rich_items(true)
        .with_check_side(MenuCheckSide::Left)
        .with_icons(MenuIcons::from_root("/explorer-media"))
        .with_popup_id("list-options-menu")
        .with_popup_anchor("list-options")
        .with_popup_placement(MenuPopupPlacement::Dropdown)
        .with_popup_classes("kit-menu-popup kit-alert-menu")
        .render(self.menu == MenuOpen::Options);

        foundation_ui_runtime::html! {
            <Stack id="list-toolbar" class="example-toolbar" axis="horizontal" align="center" spacing="0">
                {goto_menu}{options_menu}
            </Stack>
        }
    }

    fn render_legacy_controls<const SERVER: bool>(&self, ctx: &Ctx) -> Html {
        let go = sample_actions::button::<SERVER, Samples>(
            "List",
            "go-to",
            foundation_i18n::text!(ctx, "Go to item 50"),
        )
        .render(true);
        let reset = sample_actions::button::<SERVER, Samples>(
            "List",
            "reset",
            foundation_i18n::text!(ctx, "Reset sample"),
        )
        .render(true);
        let summary = self.legacy_row.map_or_else(
            || foundation_i18n::text!(ctx, "No selected row"),
            |n| foundation_i18n::text!(ctx, "Selected: Item {n}", n = n),
        );
        foundation_ui_runtime::html! {
            <Stack id="list-workflow-controls" hidden="true">
                {go}{reset}
                <Text id="list-current" hidden="true">{summary}</Text>
            </Stack>
        }
    }
}

fn menu_cmd<const SERVER: bool>(
    name: &'static str,
    label: &'static str,
    action: &str,
    value: &'static str,
    checked: Option<bool>,
) -> MenuEntry {
    let mut cmd = MenuCommand::new(name, label, action.to_owned(), value);
    if let Some(checked) = checked {
        cmd = cmd.with_checked(checked);
    }
    let cmd = if SERVER { cmd.with_action_state() } else { cmd };
    MenuEntry::Command(cmd)
}
