//! Render the Sheet gallery with edge placements, searchable food list, nested alert, and focus restoration.

use std::borrow::Cow;

use foundation_context::Ctx;
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use super::Site;
use crate::components::{
    collections::Scrollbar,
    fields::{CalendarDate, DatePicker, DatePickerLabels},
    menus::{Menu, MenuCheckSide, MenuCommand, MenuEntry, MenuIcons, MenuPopupPlacement},
    overlays::{
        AlertDialog, AlertDialogFooterLayout, Notification, Sheet, SheetEdge, SheetTitle, Tooltip,
        TooltipPlacement,
    },
    visuals::Icon,
    Button, CancelButton, TextInput,
};
use crate::stories::explorer::document::{input_error, with_state};

const FOODS: [&str; 49] = [
    "Baguette (France)",
    "Baklava (Turkey)",
    "Beef Wellington (UK)",
    "Biryani (India)",
    "Borscht (Ukraine)",
    "Bratwurst (Germany)",
    "Bulgogi (Korea)",
    "Burrito (USA)",
    "Ceviche (Peru)",
    "Chicken Tikka Masala (India)",
    "Churrasco (Brazil)",
    "Couscous (North Africa)",
    "Croissant (France)",
    "Dim Sum (China)",
    "Empanada (Argentina)",
    "Fajitas (Mexico)",
    "Falafel (Middle East)",
    "Feijoada (Brazil)",
    "Fish and Chips (UK)",
    "Fondue (Switzerland)",
    "Goulash (Hungary)",
    "Haggis (Scotland)",
    "Kebab (Middle East)",
    "Kimchi (Korea)",
    "Lasagna (Italy)",
    "Maple Syrup Pancakes (Canada)",
    "Moussaka (Greece)",
    "Pad Thai (Thailand)",
    "Paella (Spain)",
    "Pancakes (USA)",
    "Pasta Carbonara (Italy)",
    "Pavlova (Australia)",
    "Peking Duck (China)",
    "Pho (Vietnam)",
    "Pierogi (Poland)",
    "Pizza (Italy)",
    "Poutine (Canada)",
    "Pretzel (Germany)",
    "Ramen (Japan)",
    "Rendang (Indonesia)",
    "Sashimi (Japan)",
    "Satay (Indonesia)",
    "Shepherd's Pie (Ireland)",
    "Sushi (Japan)",
    "Tacos (Mexico)",
    "Tandoori Chicken (India)",
    "Tortilla (Spain)",
    "Tzatziki (Greece)",
    "Wiener Schnitzel (Austria)",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SheetMode {
    Placement(SheetEdge),
    Scrollable,
}

#[derive(Debug)]
struct SheetOptions {
    overlay: bool,
    overlay_closable: bool,
    open: bool,
}

impl Default for SheetOptions {
    fn default() -> Self {
        Self {
            overlay: true,
            overlay_closable: true,
            open: false,
        }
    }
}

#[derive(Debug)]
pub(super) struct Examples {
    options: SheetOptions,
    active: Option<SheetMode>,
    confirm_open: bool,
    dob_open: bool,
    draft_name: String,
    focus_draft: String,
    dob_value: String,
    search_query: String,
    confirmed_food: Option<String>,
    selected_food: Option<String>,
    liked_count: usize,
    notices: Vec<(usize, &'static str)>,
    next_notice_id: usize,
}

impl Default for Examples {
    fn default() -> Self {
        Self {
            options: SheetOptions::default(),
            active: None,
            confirm_open: false,
            dob_open: false,
            draft_name: String::new(),
            focus_draft: String::new(),
            dob_value: String::new(),
            search_query: String::new(),
            confirmed_food: None,
            selected_food: None,
            liked_count: 0,
            notices: Vec::new(),
            next_notice_id: 1,
        }
    }
}

impl Examples {
    pub(super) fn reset(&mut self) {
        *self = Self::default();
    }

    fn push_notice(&mut self, message: &'static str) {
        let id = self.next_notice_id;
        self.next_notice_id += 1;
        self.notices.push((id, message));
    }

    fn matching_foods(&self) -> Vec<(usize, &'static str)> {
        let query = self.search_query.to_ascii_lowercase();
        FOODS
            .iter()
            .enumerate()
            .filter(|(_, food)| query.is_empty() || food.to_ascii_lowercase().contains(&query))
            .map(|(index, &food)| (index, food))
            .collect()
    }

    fn handle_tap(&mut self, value: &str) -> bool {
        if let Some(day) = value.strip_prefix("dob:") {
            day.clone_into(&mut self.dob_value);
            self.dob_open = false;
            return true;
        }
        if let Some(raw_index) = value.strip_prefix("select-food:") {
            if let Ok(index) = raw_index.parse::<usize>() {
                if let Some(&food) = FOODS.get(index) {
                    self.confirmed_food = Some(food.to_owned());
                    self.selected_food = Some(food.to_owned());
                    return true;
                }
            }
            return false;
        }
        if value.starts_with("like-food:") {
            self.liked_count += 1;
            return true;
        }
        match value {
            "options" => {
                self.options.open = !self.options.open;
                true
            }
            "option-overlay" => {
                self.options.overlay = !self.options.overlay;
                true
            }
            "option-overlay-closable" => {
                self.options.overlay_closable = !self.options.overlay_closable;
                true
            }
            "open-left" => {
                self.options.open = false;
                self.active = Some(SheetMode::Placement(SheetEdge::Left));
                true
            }
            "open-top" => {
                self.options.open = false;
                self.active = Some(SheetMode::Placement(SheetEdge::Top));
                true
            }
            "open-right" => {
                self.options.open = false;
                self.active = Some(SheetMode::Placement(SheetEdge::Right));
                true
            }
            "open-bottom" => {
                self.options.open = false;
                self.active = Some(SheetMode::Placement(SheetEdge::Bottom));
                true
            }
            "open-scrollable" => {
                self.options.open = false;
                self.active = Some(SheetMode::Scrollable);
                true
            }
            "confirm" | "cancel" | "close" => {
                self.confirm_open = false;
                self.dob_open = false;
                self.active = None;
                true
            }
            "test-notification" => {
                self.push_notice("Hello this is message from Sheet.");
                true
            }
            "open-confirm-dialog" => {
                self.confirm_open = true;
                true
            }
            "confirm-ok" => {
                self.confirm_open = false;
                self.push_notice("You have pressed ok.");
                true
            }
            "confirm-cancel" => {
                self.confirm_open = false;
                self.push_notice("You have pressed cancel.");
                true
            }
            "dob-toggle" => {
                self.dob_open = !self.dob_open;
                true
            }
            "test-action" => {
                self.push_notice("You have clicked the TestAction.");
                true
            }
            "reset" => {
                self.reset();
                true
            }
            _ => false,
        }
    }

    pub(super) fn render<const SERVER: bool>(&self, site: Site, ctx: &Ctx) -> Html {
        if matches!(site, Site::Preview) {
            let right = button::<SERVER>(
                "sheet-open-right",
                "open-right",
                "Right Sheet...",
                "kit-sheet-button",
            );
            let modal = self.render_sheet::<SERVER>(ctx);
            return foundation_ui_runtime::html! { <Stack spacing="8">{right}{modal}</Stack> };
        }

        let toolbar = self.render_toolbar::<SERVER>();
        let placement = render_placement::<SERVER>();
        let scrollable = render_scrollable::<SERVER>();
        let focus_back = self.render_focus_back::<SERVER>();
        let selection = self.selected_food.as_ref().map(|food| {
            let selected = food.clone();
            foundation_ui_runtime::html! {
                <Stack id="sheet-selection-report" axis="horizontal" spacing="4" class="kit-sheet-report">
                    <Text id="sheet-selection-prefix">{"You have selected:"}</Text>
                    <Text id="sheet-selected-food" class="kit-sheet-selected">{selected}</Text>
                </Stack>
            }
        });
        let notices = self.render_notifications();
        let sheet_modal = self.render_sheet::<SERVER>(ctx);
        let confirm_modal = self.render_confirm_dialog::<SERVER>();

        foundation_ui_runtime::html! {
            <Stack class="kit-sheet-page" spacing="24">
                {toolbar}
                <Stack class="kit-sheet-sections" spacing="48">
                    {placement}
                    {scrollable}
                    {focus_back}
                </Stack>
                {selection}
                {notices}
                {sheet_modal}
                {confirm_modal}
            </Stack>
        }
    }

    fn render_toolbar<const SERVER: bool>(&self) -> Html {
        let options = button::<SERVER>(
            "sheet-options",
            "options",
            "Options",
            "sheet-options-trigger",
        );
        let menu = self.options.open.then(|| {
            let entries = vec![
                make_option_command::<SERVER>(
                    "sheet-option-overlay",
                    "Overlay",
                    "option-overlay",
                    self.options.overlay,
                ),
                make_option_command::<SERVER>(
                    "sheet-option-overlay-closable",
                    "Close on overlay click",
                    "option-overlay-closable",
                    self.options.overlay_closable,
                ),
            ];
            Menu::popup("sheet-options-menu", entries)
                .with_popup_anchor("sheet-options")
                .with_popup_placement(MenuPopupPlacement::Dropdown)
                .with_rich_items(true)
                .with_check_side(MenuCheckSide::Left)
                .with_icons(MenuIcons::from_root("/explorer-media"))
                .with_popup_classes("kit-menu-popup kit-sheet-options-menu")
                .render_popup()
        });
        foundation_ui_runtime::html! {
            <Stack class="example-toolbar" axis="horizontal">
                <Stack>{options}{menu}</Stack>
            </Stack>
        }
    }

    fn render_focus_back<const SERVER: bool>(&self) -> Html {
        let mut input = TextInput::new("sheet-focus-input", "For test focus back on dialog close.")
            .with_placeholder("For test focus back on dialog close.")
            .with_utility_classes("kit-sheet-focus-input")
            .with_change(action_ref::<SERVER>())
            .with_submit(action_ref::<SERVER>());
        if SERVER {
            input = input.with_action_state();
        }
        let input_node = input.render(self.focus_draft.clone());

        let test_action = button::<SERVER>(
            "sheet-test-action",
            "test-action",
            "Test Action",
            "kit-sheet-button",
        );
        let tipped = Tooltip::new(
            "sheet-test-action-tip",
            "This button for test dispatch action, to make sure when Dialog close,\nthis still can handle the action.",
        )
        .with_placement(TooltipPlacement::TopCenter)
        .with_desktop_trigger()
        .render(Some(test_action));

        let group = foundation_ui_runtime::html! {
            <Stack width="512" align="center" spacing="16" class="kit-sheet-focus-group">
                {input_node}
                {tipped}
            </Stack>
        };
        section("sheet-focus-back", "Focus back test", None, group)
    }

    fn render_notifications(&self) -> Option<Html> {
        if self.notices.is_empty() {
            return None;
        }
        let mut group = Notification::new("sheet-notifications");
        for (id, message) in &self.notices {
            group.push(format!("sheet-notice-{id}"), *message);
        }
        Some(group.render())
    }

    fn render_sheet<const SERVER: bool>(&self, ctx: &Ctx) -> Option<Html> {
        let mode = self.active?;
        match mode {
            SheetMode::Scrollable => {
                let mut sheet = Sheet::new("sheet-panel", "Scrollable Sheet", SheetEdge::Right)
                    .with_overlay(true)
                    .with_dismiss_on_outside_click(true)
                    .with_escape_dismiss(true)
                    .with_auto_focus(true)
                    .with_width("350")
                    .with_utility_classes(
                        "kit-sheet-modal kit-sheet-scrollable-panel kit-sheet-edge-right",
                    )
                    .with_body_utility_classes("kit-sheet-scroll-body");
                sheet.open();
                let header = sheet_header::<SERVER>("Scrollable Sheet");
                let lines = (1..=150)
                    .map(|index| {
                        let id = format!("sheet-scroll-line-{index}");
                        foundation_ui_runtime::html! {
                            <Text id={id} class="kit-sheet-scroll-line">{"This is a scrollable sheet."}</Text>
                        }
                    })
                    .collect::<Vec<_>>();
                let body = foundation_ui_runtime::html! {
                    <Stack id="sheet-scroll-lines" spacing="4">{lines}</Stack>
                };
                sheet.render_layout(Some(header), body, None)
            }
            SheetMode::Placement(edge) => {
                let (size_class, edge_class) = match edge {
                    SheetEdge::Left | SheetEdge::Start => (
                        "kit-sheet-modal kit-sheet-vertical-panel",
                        "kit-sheet-edge-left",
                    ),
                    SheetEdge::Right | SheetEdge::End => (
                        "kit-sheet-modal kit-sheet-vertical-panel",
                        "kit-sheet-edge-right",
                    ),
                    SheetEdge::Top => (
                        "kit-sheet-modal kit-sheet-horizontal-panel",
                        "kit-sheet-edge-top",
                    ),
                    SheetEdge::Bottom => (
                        "kit-sheet-modal kit-sheet-horizontal-panel",
                        "kit-sheet-edge-bottom",
                    ),
                };
                let mut sheet = Sheet::new("sheet-panel", "Sheet Title", edge)
                    .with_overlay(self.options.overlay)
                    .with_dismiss_on_outside_click(self.options.overlay_closable)
                    .with_escape_dismiss(true)
                    .with_auto_focus(true)
                    .with_utility_classes(format!("{size_class} {edge_class}"))
                    .with_body_utility_classes("kit-sheet-form-body");
                sheet = match edge {
                    SheetEdge::Top | SheetEdge::Bottom => sheet.with_height("540"),
                    _ => sheet.with_width("400"),
                };
                sheet.open();
                let header = sheet_header::<SERVER>("Sheet Title");
                let body = self.render_sheet_form::<SERVER>(ctx);
                let footer = render_sheet_footer::<SERVER>();
                sheet.render_layout(Some(header), body, Some(footer))
            }
        }
    }

    fn render_sheet_form<const SERVER: bool>(&self, _ctx: &Ctx) -> Html {
        let mut name_input = TextInput::new("sheet-name-input", "Your Name")
            .with_placeholder("Your Name")
            .with_utility_classes("kit-sheet-input")
            .with_change(action_ref::<SERVER>())
            .with_submit(action_ref::<SERVER>());
        if SERVER {
            name_input = name_input.with_action_state();
        }
        let name_field = name_input.render(self.draft_name.clone());
        let dob_widget = self.render_dob_picker::<SERVER>();
        let test_notice = button::<SERVER>(
            "sheet-test-notification",
            "test-notification",
            "Test Notification",
            "kit-sheet-button",
        );
        let open_confirm = button::<SERVER>(
            "sheet-open-confirm-dialog",
            "open-confirm-dialog",
            "Open Confirm Dialog",
            "kit-sheet-button",
        );
        let food_list = self.render_food_list::<SERVER>();

        foundation_ui_runtime::html! {
            <Stack spacing="12" class="kit-sheet-form-stack">
                {name_field}
                {dob_widget}
                {test_notice}
                {open_confirm}
                {food_list}
            </Stack>
        }
    }

    fn render_dob_picker<const SERVER: bool>(&self) -> Html {
        let mut picker =
            DatePicker::date("sheet-dob-picker", "Date of Birth", action_ref::<SERVER>())
                .with_opener_classes("kit-sheet-dob-button");
        if self.dob_open {
            picker.open();
        }
        if let Ok(date) = self.dob_value.parse::<CalendarDate>() {
            let _ = picker.open();
            let _ = picker.select(date);
            let _ = picker.confirm();
        }
        let dob_days = (1..=28_u8).filter_map(|day| {
            let date = CalendarDate::new(2025, 1, day)?;
            Some((date, day.to_string()))
        });
        if self.dob_open {
            return picker.render_picker(
                DatePickerLabels {
                    open: if self.dob_value.is_empty() {
                        "Date of Birth".into()
                    } else {
                        self.dob_value.clone().into()
                    },
                    confirm: "Confirm".into(),
                    cancel: "Cancel".into(),
                },
                dob_days,
            );
        }
        let dob_label = if self.dob_value.is_empty() {
            "Date of Birth".to_owned()
        } else {
            self.dob_value.clone()
        };
        let trigger = button::<SERVER>(
            "sheet-dob-toggle",
            "dob-toggle",
            dob_label,
            "kit-sheet-dob-button",
        );
        let cal_icon = Icon::new("sheet-dob-icon", "Calendar")
            .with_utility_classes("icon-tint kit-sheet-dob-icon")
            .render("/explorer-media/calendar.svg");
        foundation_ui_runtime::html! {
            <Stack axis="horizontal" align="center" spacing="8" class="kit-sheet-dob-row">
                {trigger}{cal_icon}
            </Stack>
        }
    }

    fn render_food_list<const SERVER: bool>(&self) -> Html {
        let mut search = TextInput::new("sheet-food-search", "Search")
            .with_placeholder("Search...")
            .with_search_icon()
            .with_utility_classes("kit-sheet-search")
            .with_change(action_ref::<SERVER>())
            .with_submit(action_ref::<SERVER>());
        if SERVER {
            search = search.with_action_state();
        }
        let search_input = search.render(self.search_query.clone());
        let matches = self.matching_foods();
        let list_content = if matches.is_empty() {
            let mut inbox = Icon::new("sheet-food-empty-icon", "Inbox")
                .with_utility_classes("icon-tint kit-sheet-empty-icon")
                .render("/explorer-media/inbox.svg");
            inbox.attributes.extend([
                ("width".into(), "50".into()),
                ("height".into(), "50".into()),
            ]);
            foundation_ui_runtime::html! {
                <Stack id="sheet-food-empty-state" class="kit-sheet-empty-state" align="center" spacing="8">
                    {inbox}
                    <Text id="sheet-food-empty" class="kit-sheet-empty-text">{"No matches found"}</Text>
                </Stack>
            }
        } else {
            let rows = matches
                .iter()
                .map(|&(index, food)| self.render_food_row::<SERVER>(index, food))
                .collect::<Vec<_>>();
            Scrollbar::new("sheet-food-scroll", rows.len(), 6).render_rows(rows)
        };
        foundation_ui_runtime::html! {
            <Stack id="sheet-food-list" class="kit-sheet-food-list" spacing="4">
                {search_input}
                <Stack id="sheet-food-results">{list_content}</Stack>
            </Stack>
        }
    }

    fn render_food_row<const SERVER: bool>(&self, index: usize, food: &'static str) -> Html {
        let is_confirmed = self.confirmed_food.as_deref() == Some(food);
        let select = button::<SERVER>(
            &format!("sheet-food-row-{index}"),
            &format!("select-food:{index}"),
            food,
            if is_confirmed {
                "kit-sheet-food-row kit-sheet-food-confirmed"
            } else {
                "kit-sheet-food-row"
            },
        );
        let check = is_confirmed.then(|| {
            let mut icon = Icon::new(format!("sheet-food-check-{index}"), "Check")
                .with_utility_classes("icon-tint kit-sheet-row-check")
                .render("/explorer-media/check.svg");
            icon.attributes.extend([
                ("width".into(), "16".into()),
                ("height".into(), "16".into()),
            ]);
            icon
        });
        let mut heart_icon = Icon::new(format!("sheet-food-heart-icon-{index}"), "")
            .with_utility_classes("icon-tint kit-sheet-heart-icon")
            .render("/explorer-media/heart.svg");
        heart_icon.attributes.extend([
            ("width".into(), "18".into()),
            ("height".into(), "18".into()),
        ]);
        let like = make_button::<SERVER>(
            format!("sheet-food-like-{index}"),
            "Like",
            format!("like-food:{index}"),
            "kit-sheet-like-button",
        )
        .render_with_content(heart_icon, true);
        foundation_ui_runtime::html! {
            <Stack id={format!("sheet-food-item-{index}")} axis="horizontal" align="center" spacing="8" class="kit-sheet-list-row">
                {select}{check}{like}
            </Stack>
        }
    }

    fn render_confirm_dialog<const SERVER: bool>(&self) -> Option<Html> {
        if !self.confirm_open {
            return None;
        }
        let mut dialog = AlertDialog::new("sheet-confirm-modal", "Confirm")
            .with_utility_classes("kit-confirm-modal")
            .with_content_utility_classes("kit-confirm-wide")
            .with_body_utility_classes("kit-confirm-body")
            .with_footer_layout(AlertDialogFooterLayout::Horizontal)
            .with_footer_utility_classes("kit-confirm-wide kit-confirm-actions");
        dialog.open();

        let copy = foundation_ui_runtime::html! {
            <Stack class="kit-confirm-copy" spacing="8">
                <Text id="sheet-confirm-message" class="kit-confirm-description">{"Confirm dialog opened from sheet."}</Text>
            </Stack>
        };
        let ok = button::<SERVER>(
            "sheet-confirm-ok",
            "confirm-ok",
            "OK",
            "kit-confirm-button kit-confirm-primary",
        );
        let escape_cancel =
            CancelButton::new("sheet-confirm-escape", "Cancel", action_ref::<SERVER>())
                .with_value("confirm-cancel")
                .with_utility_classes("modal-escape-only");
        let escape_cancel = if SERVER {
            escape_cancel.with_action_state()
        } else {
            escape_cancel
        }
        .render(true);

        let mut modal = dialog.render_layout(copy, ok, None)?;
        modal.children.push(escape_cancel);
        Some(modal)
    }
}

fn sheet_header<const SERVER: bool>(title: &'static str) -> Html {
    let heading = SheetTitle::new("sheet-title", title)
        .with_utility_classes("kit-sheet-title")
        .render();
    let mut close_icon = Icon::new("sheet-header-close-icon", "")
        .with_utility_classes("icon-tint kit-sheet-close-icon")
        .render("/explorer-media/close.svg");
    close_icon.attributes.extend([
        ("width".into(), "16".into()),
        ("height".into(), "16".into()),
    ]);
    let close = make_button::<SERVER>(
        "sheet-header-close".to_owned(),
        "Close",
        "close".to_owned(),
        "kit-sheet-close-button",
    )
    .render_with_content(close_icon, true);
    foundation_ui_runtime::html! {
        <Stack id="sheet-header" axis="horizontal" align="center" class="kit-sheet-header">
            {heading}
            {close}
        </Stack>
    }
}

fn render_sheet_footer<const SERVER: bool>() -> Html {
    let confirm = button::<SERVER>(
        "sheet-confirm",
        "confirm",
        "Confirm",
        "kit-confirm-button kit-confirm-primary",
    );
    let cancel = CancelButton::new("sheet-cancel", "Cancel", action_ref::<SERVER>())
        .with_value("cancel")
        .with_utility_classes("kit-confirm-button kit-confirm-outline");
    let cancel = if SERVER {
        cancel.with_action_state()
    } else {
        cancel
    }
    .render(true);
    foundation_ui_runtime::html! {
        <Stack id="sheet-footer" axis="horizontal" align="center" spacing="24" class="kit-sheet-footer">
            {confirm}{cancel}
        </Stack>
    }
}

fn render_placement<const SERVER: bool>() -> Html {
    let left = button::<SERVER>(
        "sheet-open-left",
        "open-left",
        "Left Sheet...",
        "kit-sheet-button",
    );
    let top = button::<SERVER>(
        "sheet-open-top",
        "open-top",
        "Top Sheet...",
        "kit-sheet-button",
    );
    let right = button::<SERVER>(
        "sheet-open-right",
        "open-right",
        "Right Sheet...",
        "kit-sheet-button",
    );
    let bottom = button::<SERVER>(
        "sheet-open-bottom",
        "open-bottom",
        "Bottom Sheet...",
        "kit-sheet-button",
    );
    let row = foundation_ui_runtime::html! {
        <Stack axis="horizontal" spacing="16" class="example-wrap kit-sheet-placement-row">
            {left}{top}{right}{bottom}
        </Stack>
    };
    section(
        "sheet-placement",
        "Placement",
        Some("Open a sheet from any edge of the window."),
        row,
    )
}

fn render_scrollable<const SERVER: bool>() -> Html {
    let trigger = button::<SERVER>(
        "sheet-open-scrollable",
        "open-scrollable",
        "Scrollable Sheet...",
        "kit-sheet-button",
    );
    let group = foundation_ui_runtime::html! {
        <Stack width="480" align="center" class="kit-sheet-group">
            {trigger}
        </Stack>
    };
    section("sheet-scrollable", "Scrollable Sheet", None, group)
}

fn section(id: &str, title: &str, description: Option<&str>, body: Html) -> Html {
    let heading = format!("{id}-heading");
    let frame = format!("{id}-frame");
    let caption = description.map(|text| {
        let description_id = format!("{id}-description");
        let text = text.to_owned();
        foundation_ui_runtime::html! {
            <Text id={description_id} class="att-caption">{text}</Text>
        }
    });
    let title = title.to_owned();
    foundation_ui_runtime::html! {
        <Stack class="example-block" spacing="0">
            <Text id={heading} class="att-heading">{title}</Text>
            {caption}
            <Stack id={frame} class="att-frame" align="center">
                {body}
            </Stack>
        </Stack>
    }
}

fn make_button<const SERVER: bool>(
    id: String,
    label: &'static str,
    value: String,
    classes: &'static str,
) -> Button {
    let btn = Button::new(id, label, action_ref::<SERVER>())
        .with_value(value)
        .with_utility_classes(classes);
    if SERVER {
        btn.with_action_state()
    } else {
        btn
    }
}

fn button<const SERVER: bool>(
    id: &str,
    value: &str,
    label: impl Into<Cow<'static, str>>,
    classes: &'static str,
) -> Html {
    let label = label.into();
    let btn = Button::new(id.to_owned(), label, action_ref::<SERVER>())
        .with_value(value.to_owned())
        .with_utility_classes(classes);
    if SERVER { btn.with_action_state() } else { btn }.render(true)
}

fn make_option_command<const SERVER: bool>(
    id: &'static str,
    label: &'static str,
    value: &'static str,
    checked: bool,
) -> MenuEntry {
    let mut cmd = MenuCommand::checkbox(id, label, action_ref::<SERVER>(), value, checked)
        .with_utility_classes("kit-menu-row notif-menu-row");
    if SERVER {
        cmd = cmd.with_action_state();
    }
    MenuEntry::Command(cmd)
}

fn action_ref<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerAction, String>()
    } else {
        typed_action_reference::<LocalAction, String>()
    }
}

fn handle<const SERVER: bool, S>(
    ctx: &Context,
    token: &str,
    event: &Interaction<S>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Sheet")?;

        if matches!(event.event_name.as_str(), "input" | "change" | "submit") {
            if site.owns(document, "sheet-focus-input", event) {
                document
                    .panel_state
                    .overlays
                    .sheet
                    .focus_draft
                    .clone_from(&event.input_value);
                return Ok(());
            }
            if site.owns(document, "sheet-name-input", event) {
                document
                    .panel_state
                    .overlays
                    .sheet
                    .draft_name
                    .clone_from(&event.input_value);
                return Ok(());
            }
            if site.owns(document, "sheet-food-search", event) {
                document
                    .panel_state
                    .overlays
                    .sheet
                    .search_query
                    .clone_from(&event.input_value);
                return crate::stories::explorer::catalog::replace_sample_target::<SERVER>(
                    ctx,
                    document,
                    "Sheet",
                    site,
                    "sheet-food-results",
                );
            }
        }

        if event.event_name == "change" {
            if site.owns(document, "sheet-option-overlay", event) {
                let opts = &mut document.panel_state.overlays.sheet.options;
                opts.overlay = event.input_value.parse::<bool>().unwrap_or(!opts.overlay);
                return site.replace::<SERVER>(ctx, document, "Sheet");
            }
            if site.owns(document, "sheet-option-overlay-closable", event) {
                let opts = &mut document.panel_state.overlays.sheet.options;
                opts.overlay_closable = event
                    .input_value
                    .parse::<bool>()
                    .unwrap_or(!opts.overlay_closable);
                return site.replace::<SERVER>(ctx, document, "Sheet");
            }
        }

        if matches!(event.event_name.as_str(), "tap" | "click") {
            let state = &mut document.panel_state.overlays.sheet;
            if let Some(date) = event.input_value.strip_prefix("date:") {
                if let Ok(parsed) = date.parse::<CalendarDate>() {
                    state.dob_value = parsed.to_string();
                    state.dob_open = false;
                    return site.replace::<SERVER>(ctx, document, "Sheet");
                }
            }
            match event.input_value.as_str() {
                DatePicker::OPEN if !state.dob_open => {
                    state.dob_open = true;
                    return site.replace::<SERVER>(ctx, document, "Sheet");
                }
                DatePicker::CANCEL | DatePicker::CONFIRM if state.dob_open => {
                    state.dob_open = false;
                    return site.replace::<SERVER>(ctx, document, "Sheet");
                }
                DatePicker::CLEAR if state.dob_open => {
                    state.dob_value.clear();
                    state.dob_open = false;
                    return site.replace::<SERVER>(ctx, document, "Sheet");
                }
                _ => {}
            }
            if state.handle_tap(&event.input_value) {
                return site.replace::<SERVER>(ctx, document, "Sheet");
            }
        }

        Err(input_error("Choose a named Sheet control"))
    })?
}

struct LocalAction;
struct ServerAction;

impl RenderPlatform for LocalAction {
    type State = ();
    type Input = String;
    const NAME: &'static str = "explorer_sheet_action";

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action updates the Sheet gallery immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        handle::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerAction {
    type State = String;
    type Input = String;
    const NAME: &'static str = "explorer_sheet_action";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action updates the Sheet gallery immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        handle::<true, _>(ctx, &event.state, &event)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerAction)
    } else {
        actions.register(LocalAction)
    }
}
