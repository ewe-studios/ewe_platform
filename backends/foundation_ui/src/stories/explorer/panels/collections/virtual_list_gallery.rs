//! Render the `VirtualList` Kit parity gallery with datasets, axes, and scroll targets.

use std::num::{NonZeroU32, NonZeroUsize};

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use crate::{
    components::{
        collections::{ScrollbarAxis, ScrollbarPlacement, VirtualList},
        menus::{Menu, MenuCheckSide, MenuCommand, MenuEntry, MenuIcons, MenuPopupPlacement},
        Button,
    },
    shared::rows::VirtualListViewport,
    stories::explorer::{
        catalog::replace_sample_target,
        document::{input_error, with_state},
        panels::Site,
    },
};

const ROW_HEIGHT: NonZeroU32 = NonZeroU32::new(34).unwrap();
const VIEWPORT_LIMIT: NonZeroUsize = NonZeroUsize::new(64).unwrap();
const VIEWPORT_ID: &str = "virtual-list-rows";

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Dataset {
    #[default]
    InitialStandard,
    Standard,
    Wide,
    Stress,
    Short,
}

impl Dataset {
    const MENU: [Self; 4] = [Self::Standard, Self::Wide, Self::Stress, Self::Short];

    const fn label(self) -> &'static str {
        match self {
            Self::InitialStandard | Self::Standard => "Standard",
            Self::Wide => "Wide",
            Self::Stress => "Stress",
            Self::Short => "Short",
        }
    }

    const fn key(self) -> &'static str {
        match self {
            Self::InitialStandard | Self::Standard => "standard",
            Self::Wide => "wide",
            Self::Stress => "stress",
            Self::Short => "short",
        }
    }

    const fn rows(self) -> usize {
        match self {
            Self::InitialStandard | Self::Standard => 5000,
            Self::Wide => 100,
            Self::Stress => 500_000,
            Self::Short => 5,
        }
    }

    const fn columns(self) -> usize {
        match self {
            Self::InitialStandard | Self::Wide | Self::Stress => 100,
            Self::Standard => 30,
            Self::Short => 10,
        }
    }

    const fn is_standard(self) -> bool {
        matches!(self, Self::InitialStandard | Self::Standard)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum MenuOpen {
    #[default]
    None,
    Dataset,
    Axis,
}

/// Interactive state for the desktop `VirtualList` gallery.
#[derive(Debug)]
pub(in super::super) struct Gallery {
    dataset: Dataset,
    axis: ScrollbarAxis,
    menu: MenuOpen,
    list: Option<VirtualList>,
    legacy_selected: Option<usize>,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            dataset: Dataset::InitialStandard,
            axis: ScrollbarAxis::Both,
            menu: MenuOpen::None,
            list: None,
            legacy_selected: None,
        }
    }
}

struct LocalVirtualList;
struct ServerVirtualList;

#[foundation_ui_runtime::view_defaults(name = "change_explorer_virtual_list_gallery")]
impl RenderPlatform for LocalVirtualList {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "VirtualList gallery actions update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        handle::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerVirtualList {
    type State = String;
    type Input = String;
    const NAME: &'static str = "change_explorer_virtual_list_gallery";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "VirtualList gallery actions update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        handle::<true, _>(ctx, &event.state, &event)
    }
}

pub(in super::super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerVirtualList)
    } else {
        actions.register(LocalVirtualList)
    }
}

fn action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerVirtualList, String>()
    } else {
        typed_action_reference::<LocalVirtualList, String>()
    }
}

fn make_list<const SERVER: bool>(axis: ScrollbarAxis) -> VirtualList {
    let list = VirtualList::new(VIEWPORT_ID, VIEWPORT_LIMIT, action::<SERVER>())
        .with_viewport(ROW_HEIGHT, action::<SERVER>())
        .with_axis(axis)
        .with_placement(ScrollbarPlacement::BottomRight)
        .with_auto_hide_scrollbars(true)
        .with_utility_classes("kit-vlist-scroll");
    if SERVER {
        list.with_action_state()
    } else {
        list
    }
}

#[allow(clippy::too_many_lines)]
fn handle<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "VirtualList")?;
        if event.event_name == "viewport" && site.owns(document, VIEWPORT_ID, event) {
            let range: VirtualListViewport = event
                .input_value
                .parse()
                .map_err(|_| input_error("Read a valid virtual list range"))?;
            let gallery = &mut document.panel_state.collections.virtual_list_gallery;
            let total = gallery.dataset.rows();
            let list = gallery
                .list
                .get_or_insert_with(|| make_list::<SERVER>(gallery.axis));
            if !list.update_range(total, range) {
                return Ok(());
            }
            site.refresh::<SERVER>(ctx, document, "VirtualList", &["virtual-list-visible-range"])?;
            return replace_sample_target::<SERVER>(
                ctx,
                document,
                "VirtualList",
                site,
                "virtual-list-frame",
            );
        }
        if !matches!(event.event_name.as_str(), "tap" | "click") {
            return Err(input_error("Activate a VirtualList control"));
        }
        let command = event.input_value.as_str();
        let owned = match command {
            "menu-dataset" => site.owns(document, "virtual-list-dataset", event),
            "menu-axis" => site.owns(document, "virtual-list-axis", event),
            "dataset-standard" => site.owns(document, "virtual-list-dataset-standard", event),
            "dataset-wide" => site.owns(document, "virtual-list-dataset-wide", event),
            "dataset-stress" => site.owns(document, "virtual-list-dataset-stress", event),
            "dataset-short" => site.owns(document, "virtual-list-dataset-short", event),
            "axis-both" => site.owns(document, "virtual-list-axis-both", event),
            "axis-vertical" => site.owns(document, "virtual-list-axis-vertical", event),
            "axis-horizontal" => site.owns(document, "virtual-list-axis-horizontal", event),
            "top" => site.owns(document, "virtual-list-top", event),
            "row-50" => site.owns(document, "virtual-list-jump-50", event),
            "center-25" => site.owns(document, "virtual-list-center-25", event),
            "bottom" => site.owns(document, "virtual-list-bottom", event),
            _ => false,
        };
        if !owned {
            return Err(input_error("Activate a mounted VirtualList control"));
        }
        let gallery = &mut document.panel_state.collections.virtual_list_gallery;
        let was_menu_open = gallery.menu != MenuOpen::None;
        gallery.apply::<SERVER>(command)?;
        match command {
            "menu-dataset" | "menu-axis" => replace_sample_target::<SERVER>(
                ctx,
                document,
                "VirtualList",
                site,
                "virtual-list-toolbar",
            ),
            "top" | "row-50" | "center-25" | "bottom" => {
                if was_menu_open {
                    replace_sample_target::<SERVER>(
                        ctx,
                        document,
                        "VirtualList",
                        site,
                        "virtual-list-toolbar",
                    )?;
                }
                site.refresh::<SERVER>(
                    ctx,
                    document,
                    "VirtualList",
                    &["virtual-list-visible-range"],
                )?;
                replace_sample_target::<SERVER>(
                    ctx,
                    document,
                    "VirtualList",
                    site,
                    "virtual-list-frame",
                )
            }
            _ => {
                replace_sample_target::<SERVER>(
                    ctx,
                    document,
                    "VirtualList",
                    site,
                    "virtual-list-toolbar",
                )?;
                site.refresh::<SERVER>(
                    ctx,
                    document,
                    "VirtualList",
                    &["virtual-list-visible-range"],
                )?;
                replace_sample_target::<SERVER>(
                    ctx,
                    document,
                    "VirtualList",
                    site,
                    "virtual-list-frame",
                )
            }
        }
    })?
}

impl Gallery {
    pub(in super::super) fn apply<const SERVER: bool>(
        &mut self,
        command: &str,
    ) -> Result<(), ErrorTrace<ActionError>> {
        match command {
            "menu-dataset" => {
                self.menu = if self.menu == MenuOpen::Dataset {
                    MenuOpen::None
                } else {
                    MenuOpen::Dataset
                };
            }
            "menu-axis" => {
                self.menu = if self.menu == MenuOpen::Axis {
                    MenuOpen::None
                } else {
                    MenuOpen::Axis
                };
            }
            "dataset-standard" => self.set_dataset::<SERVER>(Dataset::Standard),
            "dataset-wide" => self.set_dataset::<SERVER>(Dataset::Wide),
            "dataset-stress" => self.set_dataset::<SERVER>(Dataset::Stress),
            "dataset-short" => self.set_dataset::<SERVER>(Dataset::Short),
            "axis-both" => self.set_axis::<SERVER>(ScrollbarAxis::Both),
            "axis-vertical" => self.set_axis::<SERVER>(ScrollbarAxis::Vertical),
            "axis-horizontal" => self.set_axis::<SERVER>(ScrollbarAxis::Horizontal),
            "top" => {
                self.menu = MenuOpen::None;
                let list = self
                    .list
                    .get_or_insert_with(|| make_list::<SERVER>(self.axis));
                list.jump_to_top();
            }
            "row-50" => {
                self.menu = MenuOpen::None;
                let total = self.dataset.rows();
                let list = self
                    .list
                    .get_or_insert_with(|| make_list::<SERVER>(self.axis));
                list.jump_to_row(total, 50);
            }
            "center-25" => {
                self.menu = MenuOpen::None;
                let total = self.dataset.rows();
                let list = self
                    .list
                    .get_or_insert_with(|| make_list::<SERVER>(self.axis));
                list.center_row(total, 25);
            }
            "bottom" => {
                self.menu = MenuOpen::None;
                let total = self.dataset.rows();
                let list = self
                    .list
                    .get_or_insert_with(|| make_list::<SERVER>(self.axis));
                list.jump_to_bottom(total);
            }
            "legacy-restore" => {
                self.legacy_selected = Some(50);
            }
            "legacy-next" => {
                self.legacy_selected = Some(51);
            }
            "reset" => {
                *self = Self::default();
            }
            _ => return Err(input_error("Choose a named VirtualList command")),
        }
        Ok(())
    }

    fn set_dataset<const SERVER: bool>(&mut self, dataset: Dataset) {
        self.dataset = dataset;
        self.menu = MenuOpen::None;
        let list = self
            .list
            .get_or_insert_with(|| make_list::<SERVER>(self.axis));
        list.jump_to_top();
    }

    fn set_axis<const SERVER: bool>(&mut self, axis: ScrollbarAxis) {
        self.axis = axis;
        self.menu = MenuOpen::None;
        let mut next = make_list::<SERVER>(axis);
        if let Some(prev) = &self.list {
            let range = prev.reported_range(self.dataset.rows());
            if let Some(vp) = VirtualListViewport::new(range.start, range.end) {
                next.update_range(self.dataset.rows(), vp);
            }
        }
        self.list = Some(next);
    }

    pub(in super::super) fn render<const SERVER: bool>(&self, ctx: &Ctx) -> Html {
        let act = action::<SERVER>();
        let toolbar = self.render_toolbar::<SERVER>(&act);

        let initial = self.list.is_none().then(|| make_list::<SERVER>(self.axis));
        let list = self
            .list
            .as_ref()
            .or(initial.as_ref())
            .expect("Virtual list initialized");
        let total = self.dataset.rows();
        let cols = self.dataset.columns();
        let visible = list.reported_range(total);
        let range_label = format!("Visible: {}..{}", visible.start, visible.end);
        let col_labels: Vec<String> = (0..cols).map(|col_idx| col_idx.to_string()).collect();

        let rows = list.render_range(total, |row_idx| {
            let cells: Vec<Html> = col_labels
                .iter()
                .enumerate()
                .map(|(col_idx, col_text)| {
                    let text_value = if col_idx == 0 {
                        format!("row: {row_idx}")
                    } else {
                        col_text.clone()
                    };
                    let mut text_node = Html::view_element(
                        "Text",
                        vec![("class".into(), "kit-vlist-cell-text".into())],
                        false,
                    );
                    let mut content = Html::new();
                    content.text = Some(text_value.into());
                    text_node.children.push(content);
                    let mut cell = Html::view_element(
                        "Stack",
                        vec![
                            (
                                "id".into(),
                                format!("virtual-list-row-{row_idx}-{col_idx}").into(),
                            ),
                            ("class".into(), "kit-vlist-cell".into()),
                            ("align".into(), "center".into()),
                        ],
                        false,
                    );
                    cell.children.push(text_node);
                    cell
                })
                .collect();
            let mut row = Html::view_element(
                "Stack",
                vec![
                    ("id".into(), format!("virtual-list-row-{row_idx}").into()),
                    ("axis".into(), "horizontal".into()),
                    ("spacing".into(), "4".into()),
                    ("class".into(), "kit-vlist-row".into()),
                ],
                false,
            );
            row.children = cells;
            row
        });

        let legacy = self.render_legacy_controls::<SERVER>(ctx);

        foundation_ui_runtime::html! {
            <Stack id="virtual-list-gallery" class="example-block kit-vlist-page" spacing="20">
                <Stack spacing="8">
                    {toolbar}
                    <Text id="virtual-list-visible-range" class="kit-vlist-range">{range_label}</Text>
                </Stack>
                <Stack id="virtual-list-frame" class="kit-vlist-frame">
                    {rows}
                </Stack>
                {legacy}
            </Stack>
        }
    }

    fn render_toolbar<const SERVER: bool>(&self, act: &str) -> Html {
        let dataset_menu = self.render_dataset_menu::<SERVER>(act);
        let axis_menu = self.render_axis_menu::<SERVER>(act);

        let top_btn = toolbar_btn::<SERVER>(
            "virtual-list-top",
            "Top",
            act,
            "top",
            "kit-alert-trigger joined-center",
        )
        .render(true);
        let row50_btn = toolbar_btn::<SERVER>(
            "virtual-list-jump-50",
            "Row 50",
            act,
            "row-50",
            "kit-alert-trigger joined-center",
        )
        .render(true);
        let center25_btn = toolbar_btn::<SERVER>(
            "virtual-list-center-25",
            "Center 25",
            act,
            "center-25",
            "kit-alert-trigger joined-center",
        )
        .render(true);
        let bottom_btn = toolbar_btn::<SERVER>(
            "virtual-list-bottom",
            "Bottom",
            act,
            "bottom",
            "kit-alert-trigger joined-right",
        )
        .render(true);

        foundation_ui_runtime::html! {
            <Stack id="virtual-list-toolbar" class="example-toolbar" axis="horizontal" align="center" spacing="0">
                {dataset_menu}{axis_menu}{top_btn}{row50_btn}{center25_btn}{bottom_btn}
            </Stack>
        }
    }

    fn render_dataset_menu<const SERVER: bool>(&self, act: &str) -> Html {
        let dataset_label = format!("Dataset: {}", self.dataset.label());
        let dataset_trigger = toolbar_btn::<SERVER>(
            "virtual-list-dataset",
            &dataset_label,
            act,
            "menu-dataset",
            "kit-alert-trigger joined-left kit-vlist-dataset-btn",
        );
        let dataset_entries = Dataset::MENU
            .into_iter()
            .map(|choice| {
                let checked = if choice == Dataset::Standard {
                    self.dataset.is_standard()
                } else {
                    self.dataset == choice
                };
                menu_cmd::<SERVER>(
                    format!("virtual-list-dataset-{}", choice.key()),
                    choice.label(),
                    act,
                    format!("dataset-{}", choice.key()),
                    checked,
                )
            })
            .collect();
        Menu::new(
            "virtual-list-dataset-wrap",
            dataset_label,
            dataset_trigger,
            dataset_entries,
        )
        .with_rich_items(true)
        .with_check_side(MenuCheckSide::Left)
        .with_icons(MenuIcons::from_root("/explorer-media"))
        .with_popup_id("virtual-list-dataset-menu")
        .with_popup_anchor("virtual-list-dataset")
        .with_popup_placement(MenuPopupPlacement::Dropdown)
        .with_popup_classes("kit-menu-popup kit-alert-menu")
        .render(self.menu == MenuOpen::Dataset)
    }

    fn render_axis_menu<const SERVER: bool>(&self, act: &str) -> Html {
        let axis_label = format!("Axis: {}", self.axis.label());
        let axis_trigger = toolbar_btn::<SERVER>(
            "virtual-list-axis",
            &axis_label,
            act,
            "menu-axis",
            "kit-alert-trigger joined-center kit-vlist-axis-btn",
        );
        let axis_entries = [
            (ScrollbarAxis::Both, "both"),
            (ScrollbarAxis::Vertical, "vertical"),
            (ScrollbarAxis::Horizontal, "horizontal"),
        ]
        .into_iter()
        .map(|(choice, key)| {
            menu_cmd::<SERVER>(
                format!("virtual-list-axis-{key}"),
                choice.label(),
                act,
                format!("axis-{key}"),
                self.axis == choice,
            )
        })
        .collect();
        Menu::new(
            "virtual-list-axis-wrap",
            axis_label,
            axis_trigger,
            axis_entries,
        )
        .with_rich_items(true)
        .with_check_side(MenuCheckSide::Left)
        .with_icons(MenuIcons::from_root("/explorer-media"))
        .with_popup_id("virtual-list-axis-menu")
        .with_popup_anchor("virtual-list-axis")
        .with_popup_placement(MenuPopupPlacement::Dropdown)
        .with_popup_classes("kit-menu-popup kit-alert-menu")
        .render(self.menu == MenuOpen::Axis)
    }

    fn render_legacy_controls<const SERVER: bool>(&self, ctx: &Ctx) -> Html {
        let row_act = super::row_action::<SERVER>();
        let restore = Button::new(
            "virtual-list-restore",
            foundation_i18n::text!(ctx, "Return to row 50"),
            row_act.clone(),
        )
        .render(true);
        let next = Button::new(
            "virtual-list-next",
            foundation_i18n::text!(ctx, "Select row 51"),
            row_act.clone(),
        )
        .render(true);
        let reset = Button::new(
            "virtual-list-reset",
            foundation_i18n::text!(ctx, "Reset sample"),
            row_act,
        )
        .render(true);
        let summary = self.legacy_selected.map_or_else(
            || foundation_i18n::text!(ctx, "No selected row"),
            |number| foundation_i18n::text!(ctx, "Selected: Row {number}", number = number),
        );
        foundation_ui_runtime::html! {
            <Stack id="virtual-list-workflow-controls" hidden="true">
                {restore}{next}{reset}
                <Text id="virtual-list-current" hidden="true">{summary}</Text>
            </Stack>
        }
    }
}

fn toolbar_btn<const SERVER: bool>(
    name: &'static str,
    label: &str,
    action: &str,
    value: &'static str,
    classes: &'static str,
) -> Button {
    let button = Button::new(name, label.to_owned(), action.to_owned())
        .with_value(value)
        .with_utility_classes(classes);
    if SERVER {
        button.with_action_state()
    } else {
        button
    }
}

fn menu_cmd<const SERVER: bool>(
    name: String,
    label: &'static str,
    action: &str,
    value: impl Into<std::borrow::Cow<'static, str>>,
    checked: bool,
) -> MenuEntry {
    let cmd = MenuCommand::new(name, label, action.to_owned(), value).with_checked(checked);
    let cmd = if SERVER { cmd.with_action_state() } else { cmd };
    MenuEntry::Command(cmd)
}
