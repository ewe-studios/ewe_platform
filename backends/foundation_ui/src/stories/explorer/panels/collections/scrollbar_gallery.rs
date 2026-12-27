//! Render the `Scrollbar` Kit parity gallery with Datasets, Placements, and virtualized strips.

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
        visuals::Icon,
        Button,
    },
    shared::rows::VirtualListViewport,
    stories::explorer::{
        catalog::replace_sample_target,
        document::{input_error, with_state},
        panels::{sample_actions, Site},
    },
};

use super::Samples;

const ROW_HEIGHT: NonZeroU32 = NonZeroU32::new(50).unwrap();
const VIEWPORT_LIMIT: NonZeroUsize = NonZeroUsize::new(48).unwrap();
const VIEWPORT_ID: &str = "scrollbar-rows";

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Dataset {
    #[default]
    Standard,
    Wide,
    Stress,
    Short,
}

impl Dataset {
    const ALL: [Self; 4] = [Self::Standard, Self::Wide, Self::Stress, Self::Short];

    const fn label(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Wide => "Wide",
            Self::Stress => "Stress",
            Self::Short => "Short",
        }
    }

    const fn key(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Wide => "wide",
            Self::Stress => "stress",
            Self::Short => "short",
        }
    }

    const fn rows(self) -> usize {
        match self {
            Self::Standard => 5000,
            Self::Wide => 100,
            Self::Stress => 500_000,
            Self::Short => 5,
        }
    }

    const fn width_class(self) -> &'static str {
        match self {
            Self::Standard => "kit-scrollbar-strip-3000",
            Self::Wide | Self::Stress | Self::Short => "kit-scrollbar-strip-10000",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum SubmenuOpen {
    #[default]
    None,
    Dataset,
    Placement,
}

/// Interactive state for the desktop `Scrollbar` gallery.
#[derive(Debug, Default)]
pub(in super::super) struct Gallery {
    dataset: Dataset,
    placement: ScrollbarPlacement,
    options_open: bool,
    submenu: SubmenuOpen,
    list: Option<VirtualList>,
    legacy_opposite: bool,
}

struct LocalScrollbar;
struct ServerScrollbar;

#[foundation_ui_runtime::view_defaults(name = "change_explorer_scrollbar_gallery")]
impl RenderPlatform for LocalScrollbar {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "Scrollbar gallery actions update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        handle::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerScrollbar {
    type State = String;
    type Input = String;
    const NAME: &'static str = "change_explorer_scrollbar_gallery";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "Scrollbar gallery actions update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        handle::<true, _>(ctx, &event.state, &event)
    }
}

pub(in super::super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerScrollbar)
    } else {
        actions.register(LocalScrollbar)
    }
}

fn action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerScrollbar, String>()
    } else {
        typed_action_reference::<LocalScrollbar, String>()
    }
}

fn make_list<const SERVER: bool>(placement: ScrollbarPlacement) -> VirtualList {
    let list = VirtualList::new(VIEWPORT_ID, VIEWPORT_LIMIT, action::<SERVER>())
        .with_viewport(ROW_HEIGHT, action::<SERVER>())
        .with_axis(ScrollbarAxis::Both)
        .with_placement(placement)
        .with_auto_hide_scrollbars(true)
        .with_utility_classes("kit-scrollbar-scroll");
    if SERVER {
        list.with_action_state()
    } else {
        list
    }
}

fn handle<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Scrollbar")?;
        if event.event_name == "viewport" && site.owns(document, VIEWPORT_ID, event) {
            let range: VirtualListViewport = event
                .input_value
                .parse()
                .map_err(|_| input_error("Read a valid scrollbar range"))?;
            let gallery = &mut document.panel_state.collections.scrollbar_gallery;
            let total = gallery.dataset.rows();
            let list = gallery
                .list
                .get_or_insert_with(|| make_list::<SERVER>(gallery.placement));
            if !list.update_range(total, range) {
                return Ok(());
            }
            return replace_sample_target::<SERVER>(
                ctx,
                document,
                "Scrollbar",
                site,
                "scrollbar-frame",
            );
        }
        if !matches!(event.event_name.as_str(), "tap" | "click") {
            return Err(input_error("Activate a Scrollbar control"));
        }
        let command = event.input_value.as_str();
        let owned = match command {
            "options" => site.owns(document, "scrollbar-options", event),
            "sub-dataset" => site.owns(document, "scrollbar-opt-dataset", event),
            "sub-placement" => site.owns(document, "scrollbar-opt-placement", event),
            "dataset-standard" => site.owns(document, "scrollbar-dataset-standard", event),
            "dataset-wide" => site.owns(document, "scrollbar-dataset-wide", event),
            "dataset-stress" => site.owns(document, "scrollbar-dataset-stress", event),
            "dataset-short" => site.owns(document, "scrollbar-dataset-short", event),
            "placement-top-left" => site.owns(document, "scrollbar-placement-top-left", event),
            "placement-top-right" => site.owns(document, "scrollbar-placement-top-right", event),
            "placement-bottom-left" => {
                site.owns(document, "scrollbar-placement-bottom-left", event)
            }
            "placement-bottom-right" => {
                site.owns(document, "scrollbar-placement-bottom-right", event)
            }
            _ => false,
        };
        if !owned {
            return Err(input_error("Activate a mounted Scrollbar control"));
        }
        document
            .panel_state
            .collections
            .scrollbar_gallery
            .apply::<SERVER>(command)?;
        match command {
            "options" | "sub-dataset" | "sub-placement" => replace_sample_target::<SERVER>(
                ctx,
                document,
                "Scrollbar",
                site,
                "scrollbar-toolbar",
            ),
            _ => {
                replace_sample_target::<SERVER>(
                    ctx,
                    document,
                    "Scrollbar",
                    site,
                    "scrollbar-toolbar",
                )?;
                replace_sample_target::<SERVER>(
                    ctx,
                    document,
                    "Scrollbar",
                    site,
                    "scrollbar-frame",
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
            "options" => {
                self.options_open = !self.options_open;
                if !self.options_open {
                    self.submenu = SubmenuOpen::None;
                }
            }
            "sub-dataset" => {
                self.submenu = if self.submenu == SubmenuOpen::Dataset {
                    SubmenuOpen::None
                } else {
                    SubmenuOpen::Dataset
                };
            }
            "sub-placement" => {
                self.submenu = if self.submenu == SubmenuOpen::Placement {
                    SubmenuOpen::None
                } else {
                    SubmenuOpen::Placement
                };
            }
            "dataset-standard" => self.set_dataset::<SERVER>(Dataset::Standard),
            "dataset-wide" => self.set_dataset::<SERVER>(Dataset::Wide),
            "dataset-stress" => self.set_dataset::<SERVER>(Dataset::Stress),
            "dataset-short" => self.set_dataset::<SERVER>(Dataset::Short),
            "placement-top-left" => self.set_placement::<SERVER>(ScrollbarPlacement::TopLeft),
            "placement-top-right" => self.set_placement::<SERVER>(ScrollbarPlacement::TopRight),
            "placement-bottom-left" => self.set_placement::<SERVER>(ScrollbarPlacement::BottomLeft),
            "placement-bottom-right" => {
                self.set_placement::<SERVER>(ScrollbarPlacement::BottomRight);
            }
            "legacy-change-side" => self.legacy_opposite = !self.legacy_opposite,
            "reset" => *self = Self::default(),
            _ => return Err(input_error("Choose a named Scrollbar command")),
        }
        Ok(())
    }

    fn set_dataset<const SERVER: bool>(&mut self, dataset: Dataset) {
        self.dataset = dataset;
        self.options_open = false;
        self.submenu = SubmenuOpen::None;
        let list = self
            .list
            .get_or_insert_with(|| make_list::<SERVER>(self.placement));
        list.jump_to_top();
    }

    fn set_placement<const SERVER: bool>(&mut self, placement: ScrollbarPlacement) {
        self.placement = placement;
        self.options_open = false;
        self.submenu = SubmenuOpen::None;
        let mut next = make_list::<SERVER>(placement);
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

        let initial = self.list.is_none().then(|| make_list::<SERVER>(self.placement));
        let list = self
            .list
            .as_ref()
            .or(initial.as_ref())
            .expect("Scrollbar virtual list initialized");
        let total = self.dataset.rows();
        let width_class = self.dataset.width_class();
        let rows = list.render_range(total, |index| {
            let label = format!("Item {index}");
            foundation_ui_runtime::html! {
                <Stack id={format!("scrollbar-row-{index}")} class={format!("kit-scrollbar-row {width_class}")}>
                    <Stack class="kit-scrollbar-strip" align="start">
                        <Text id={format!("scrollbar-row-{index}-label")} class="kit-scrollbar-row-text">{label}</Text>
                    </Stack>
                </Stack>
            }
        });

        let legacy = self.render_legacy_controls::<SERVER>(ctx);

        foundation_ui_runtime::html! {
            <Stack id="scrollbar-gallery" class="example-block kit-scrollbar-page" spacing="16">
                {toolbar}
                <Stack id="scrollbar-frame" class="kit-scrollbar-frame">
                    {rows}
                </Stack>
                {legacy}
            </Stack>
        }
    }

    fn render_toolbar<const SERVER: bool>(&self, act: &str) -> Html {
        let trigger = Button::new("scrollbar-options", "Options", act.to_owned())
            .with_value("options")
            .with_utility_classes("kit-alert-trigger");
        let trigger = if SERVER {
            trigger.with_action_state()
        } else {
            trigger
        };

        let menu = Menu::new(
            "scrollbar-options-wrap",
            "Options",
            trigger,
            vec![
                MenuEntry::Submenu(
                    self.render_dataset_submenu::<SERVER>(act),
                    self.submenu == SubmenuOpen::Dataset,
                ),
                MenuEntry::Submenu(
                    self.render_placement_submenu::<SERVER>(act),
                    self.submenu == SubmenuOpen::Placement,
                ),
            ],
        )
        .with_rich_items(true)
        .with_icons(MenuIcons::from_root("/explorer-media"))
        .with_popup_id("scrollbar-options-menu")
        .with_popup_anchor("scrollbar-options")
        .with_popup_placement(MenuPopupPlacement::Dropdown)
        .with_popup_classes("kit-menu-popup kit-alert-menu")
        .render(self.options_open);

        foundation_ui_runtime::html! {
            <Stack id="scrollbar-toolbar" class="example-toolbar" axis="horizontal" align="center">
                {menu}
            </Stack>
        }
    }

    fn render_dataset_submenu<const SERVER: bool>(&self, act: &str) -> Menu {
        let dataset_items = Dataset::ALL
            .into_iter()
            .map(|choice| {
                menu_cmd::<SERVER>(
                    format!("scrollbar-dataset-{}", choice.key()),
                    choice.label(),
                    act,
                    format!("dataset-{}", choice.key()),
                    self.dataset == choice,
                )
            })
            .collect();
        let dataset_trigger = menu_trigger::<SERVER>(
            "scrollbar-opt-dataset",
            "Dataset",
            act,
            "sub-dataset",
            self.submenu == SubmenuOpen::Dataset,
        );
        Menu::new(
            "scrollbar-opt-dataset-wrap",
            "Dataset",
            dataset_trigger,
            dataset_items,
        )
        .with_trigger_content(submenu_trigger_face("scrollbar-opt-dataset", "Dataset"))
        .with_rich_items(true)
        .with_check_side(MenuCheckSide::Left)
        .with_icons(MenuIcons::from_root("/explorer-media"))
        .with_popup_id("scrollbar-dataset-menu")
        .with_popup_anchor("scrollbar-opt-dataset")
        .with_popup_placement(MenuPopupPlacement::Branch)
        .with_popup_classes("kit-menu-popup kit-alert-menu")
    }

    fn render_placement_submenu<const SERVER: bool>(&self, act: &str) -> Menu {
        let placements = [
            (ScrollbarPlacement::TopLeft, "top-left"),
            (ScrollbarPlacement::TopRight, "top-right"),
            (ScrollbarPlacement::BottomLeft, "bottom-left"),
            (ScrollbarPlacement::BottomRight, "bottom-right"),
        ];
        let placement_items = placements
            .into_iter()
            .map(|(choice, key)| {
                menu_cmd::<SERVER>(
                    format!("scrollbar-placement-{key}"),
                    choice.label(),
                    act,
                    format!("placement-{key}"),
                    self.placement == choice,
                )
            })
            .collect();
        let placement_trigger = menu_trigger::<SERVER>(
            "scrollbar-opt-placement",
            "Placement",
            act,
            "sub-placement",
            self.submenu == SubmenuOpen::Placement,
        );
        Menu::new(
            "scrollbar-opt-placement-wrap",
            "Placement",
            placement_trigger,
            placement_items,
        )
        .with_trigger_content(submenu_trigger_face(
            "scrollbar-opt-placement",
            "Placement",
        ))
        .with_rich_items(true)
        .with_check_side(MenuCheckSide::Left)
        .with_icons(MenuIcons::from_root("/explorer-media"))
        .with_popup_id("scrollbar-placement-menu")
        .with_popup_anchor("scrollbar-opt-placement")
        .with_popup_placement(MenuPopupPlacement::Branch)
        .with_popup_classes("kit-menu-popup kit-alert-menu")
    }

    fn render_legacy_controls<const SERVER: bool>(&self, ctx: &Ctx) -> Html {
        let side = if self.legacy_opposite {
            foundation_i18n::text!(ctx, "Top and left")
        } else {
            foundation_i18n::text!(ctx, "Bottom and right")
        };
        let change = sample_actions::button::<SERVER, Samples>(
            "Scrollbar",
            "change-side",
            foundation_i18n::text!(ctx, "Move scrollbars"),
        )
        .render(true);
        let reset = sample_actions::button::<SERVER, Samples>(
            "Scrollbar",
            "reset",
            foundation_i18n::text!(ctx, "Reset sample"),
        )
        .render(true);
        foundation_ui_runtime::html! {
            <Stack id="scrollbar-workflow-controls" hidden="true">
                {change}{reset}
                <Text id="scrollbar-side" hidden="true">{side}</Text>
            </Stack>
        }
    }
}

fn submenu_trigger_face(name: &'static str, label: &'static str) -> Html {
    let chevron = Icon::new(format!("{name}-chevron"), "")
        .with_size(14)
        .with_utility_classes("icon-tint kit-menu-muted")
        .render("/explorer-media/chevron-right.svg");
    foundation_ui_runtime::html! {
        <Stack axis="horizontal" align="center" spacing="6" class="kit-combo-face">
            <Text id={format!("{name}-label")} class="kit-menu-ink">{label}</Text>
            <Stack class="kit-combo-fill"/>
            {chevron}
        </Stack>
    }
}

fn menu_trigger<const SERVER: bool>(
    name: &'static str,
    label: &'static str,
    action: &str,
    value: &'static str,
    open: bool,
) -> Button {
    let btn = Button::new(name, label, action.to_owned())
        .with_value(value)
        .with_selected(open)
        .with_utility_classes("menu-item menu-trigger kit-menu-row");
    if SERVER {
        btn.with_action_state()
    } else {
        btn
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
