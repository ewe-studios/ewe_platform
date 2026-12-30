//! Showcase `foundation_ui` `Toolbar` and `ToolbarGroup` with the two-row Kit example data.

use crate::components::{
    menus::{Menu, MenuCommand, MenuEntry, MenuPopupPlacement},
    Button, Toolbar, ToolbarButton, ToolbarCombobox, ToolbarComboboxState, ToolbarGroup,
    ToolbarOption, ToolbarSearch, ToolbarSelect, ToolbarSelectState, ToolbarSize, ToolbarToggle,
    ToolbarToggleGroupState,
};

use super::{
    change_action, input_error, replace_sample_target, ActionResult, Context, Document, Html,
    Interaction, Site,
};

const SIZES: [(ToolbarSize, &str); 3] = [
    (ToolbarSize::XSmall, "toolbar-size-xsmall"),
    (ToolbarSize::Small, "toolbar-size-small"),
    (ToolbarSize::Medium, "toolbar-size-medium"),
];

const FONTS: [(&str, &str); 4] = [
    ("inter", "Inter"),
    ("sf-pro", "SF Pro"),
    ("helvetica", "Helvetica"),
    ("georgia", "Georgia"),
];

const MARKETS: [(&str, &str); 4] = [
    ("all", "All markets"),
    ("us", "US market"),
    ("hk", "Hong Kong"),
    ("sg", "Singapore"),
];

const ORDER_STATUSES: [(&str, &str); 4] = [
    ("open", "Open"),
    ("in-progress", "In progress"),
    ("filled", "Filled"),
    ("cancelled", "Cancelled"),
];

const NOOP_COMMANDS: [&str; 6] = [
    "toolbar-new",
    "toolbar-save",
    "toolbar-undo",
    "toolbar-redo",
    "toolbar-refresh",
    "toolbar-configure-columns",
];

fn sample_options(rows: &[(&'static str, &'static str)]) -> Vec<ToolbarOption> {
    rows.iter()
        .map(|&(value, label)| ToolbarOption::new(value, label))
        .collect()
}

fn size_menu_button<const SERVER: bool>(name: &str, label: &str) -> Button {
    let control = Button::new(name.to_owned(), label.to_owned(), change_action::<SERVER>())
        .with_value(name.to_owned());
    if SERVER {
        control.with_action_state()
    } else {
        control
    }
}

/// Thin gallery showcase state composed from `foundation_ui` toolbar state types.
#[derive(Debug)]
pub(super) struct Gallery {
    size: ToolbarSize,
    disabled: bool,
    size_menu_open: bool,
    formatting: ToolbarToggleGroupState,
    font: ToolbarSelectState,
    search: String,
    market: ToolbarSelectState,
    order_status: ToolbarComboboxState,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            size: ToolbarSize::Medium,
            disabled: false,
            size_menu_open: false,
            formatting: ToolbarToggleGroupState::with_pressed(["toolbar-bold"]),
            font: ToolbarSelectState::with_selected("inter"),
            search: String::new(),
            market: ToolbarSelectState::with_selected("all"),
            order_status: ToolbarComboboxState::default(),
        }
    }
}

impl Gallery {
    fn close_all_popups(&mut self) {
        self.size_menu_open = false;
        self.font.close();
        self.market.close();
        self.order_status.close();
    }

    /// Render the gallery size menu and both Kit toolbar rows using `foundation_ui` components.
    pub(super) fn render<const SERVER: bool>(&self) -> Html {
        let size_menu = self.render_size_menu::<SERVER>();
        let default_bar = self.render_default_bar::<SERVER>();
        let mixed_bar = self.render_mixed_bar::<SERVER>();
        foundation_ui_runtime::html! {
            <Stack class="button-demo-gallery" spacing="24">
                <Stack axis="horizontal" class="button-demo-section" spacing="0">
                    <Stack class="kit-combo-fill"/>
                    {size_menu}
                </Stack>
                <Stack class="kit-combo-section" spacing="0">
                    <Text id="toolbar-default-heading" class="kit-combo-heading">{"Default"}</Text>
                    <Text id="toolbar-default-description" class="kit-combo-description">
                        {"Keep document, history, and formatting commands in one compact editor toolbar."}
                    </Text>
                    <Stack id="toolbar-default-frame" class="kit-combo-frame" align="center" spacing="0">
                        {default_bar}
                    </Stack>
                </Stack>
                <Stack class="kit-combo-section toolbar-mixed-section" spacing="0">
                    <Text id="toolbar-mixed-heading" class="kit-combo-heading">{"Mixed controls"}</Text>
                    <Text id="toolbar-mixed-description" class="kit-combo-description">
                        {"Select and Combobox inherit the same density while preserving their own popup behavior."}
                    </Text>
                    <Stack id="toolbar-mixed-frame" class="kit-combo-frame" align="center" spacing="0">
                        {mixed_bar}
                    </Stack>
                </Stack>
            </Stack>
        }
    }

    fn render_size_menu<const SERVER: bool>(&self) -> Html {
        let label = format!("Size: {}", self.size.label());
        let trigger = size_menu_button::<SERVER>("toolbar-size", &label)
            .with_selected(self.size_menu_open)
            .with_utility_classes(
                "accordion-tool button-tool center-face menu-trigger selected-face toolbar-size-trigger",
            );
        let mut entries: Vec<MenuEntry> = SIZES
            .iter()
            .map(|&(scale, id)| {
                let mut cmd = MenuCommand::radio(
                    id,
                    scale.label(),
                    change_action::<SERVER>(),
                    id,
                    self.size == scale,
                )
                .with_utility_classes(
                    "accordion-option avatar-choice selected-face toolbar-menu-option",
                );
                if SERVER {
                    cmd = cmd.with_action_state();
                }
                MenuEntry::Command(cmd)
            })
            .collect();
        entries.push(MenuEntry::Separator);
        let mut disabled_cmd = MenuCommand::checkbox(
            "toolbar-option-disabled",
            "Disabled",
            change_action::<SERVER>(),
            "toolbar-option-disabled",
            self.disabled,
        )
        .with_utility_classes("accordion-option avatar-choice selected-face toolbar-menu-option");
        if SERVER {
            disabled_cmd = disabled_cmd.with_action_state();
        }
        entries.push(MenuEntry::Command(disabled_cmd));

        let mut rendered = Menu::new("toolbar-size-wrap", label, trigger, entries)
            .with_container_spacing("0")
            .with_separator_prefix("toolbar-size-divider")
            .with_popup_id("toolbar-size-menu")
            .with_popup_anchor("toolbar-size")
            .with_popup_placement(MenuPopupPlacement::Dropdown)
            .with_popup_classes("button-demo-menu toolbar-menu")
            .with_popup_spacing("0")
            .render(self.size_menu_open);
        rename_id(
            &mut rendered,
            "toolbar-size-divider-0",
            "toolbar-size-divider",
        );
        rendered
    }

    fn render_default_bar<const SERVER: bool>(&self) -> Html {
        let enabled = !self.disabled;
        let action = change_action::<SERVER>();
        let cmd = |id, label, icon, caption| {
            ToolbarButton::new(id, label, action.clone())
                .with_icon(icon)
                .with_caption(caption)
                .with_size(self.size)
                .with_action_state(SERVER)
        };
        let icon_cmd = |id, label, icon| {
            ToolbarButton::new(id, label, action.clone())
                .with_icon(icon)
                .with_size(self.size)
                .with_action_state(SERVER)
        };
        let toggle = |id, label, text| {
            ToolbarToggle::new(id, label, text, action.clone())
                .with_size(self.size)
                .with_action_state(SERVER)
        };

        let document = ToolbarGroup::new("toolbar-group-document", "Document")
            .with_toolbar_button(
                cmd("toolbar-new", "New", "/explorer-media/plus.svg", "New"),
                enabled,
            )
            .with_toolbar_button(
                cmd("toolbar-save", "Save", "/explorer-media/save.svg", "Save"),
                enabled,
            );
        let history = ToolbarGroup::new("toolbar-group-history", "History")
            .with_toolbar_button(
                icon_cmd("toolbar-undo", "Undo", "/explorer-media/undo-2.svg"),
                enabled,
            )
            .with_toolbar_button(
                icon_cmd("toolbar-redo", "Redo", "/explorer-media/redo-2.svg"),
                enabled,
            );
        let formatting = ToolbarGroup::new("toolbar-group-formatting", "Formatting")
            .with_toolbar_toggle(
                toggle("toolbar-bold", "Bold", "B"),
                self.formatting.is_pressed("toolbar-bold"),
                enabled,
            )
            .with_toolbar_toggle(
                toggle("toolbar-italic", "Italic", "I"),
                self.formatting.is_pressed("toolbar-italic"),
                enabled,
            )
            .with_toolbar_toggle(
                toggle("toolbar-underline", "Underline", "U"),
                self.formatting.is_pressed("toolbar-underline"),
                enabled,
            );
        let font = ToolbarSelect::new(
            "toolbar-font",
            "Font",
            "Font",
            action,
            sample_options(&FONTS),
        )
        .with_width_class("toolbar-w-40")
        .with_size(self.size)
        .with_action_state(SERVER)
        .render(self.font.selected(), self.font.is_open(), enabled);

        Toolbar::new("toolbar-default", "Default toolbar")
            .with_size(self.size)
            .with_group(document)
            .with_separator("toolbar-divider-1")
            .with_group(history)
            .with_separator("toolbar-divider-2")
            .with_group(formatting)
            .with_separator("toolbar-divider-3")
            .with_item(font)
            .render()
    }

    fn render_mixed_bar<const SERVER: bool>(&self) -> Html {
        let enabled = !self.disabled;
        let action = change_action::<SERVER>();
        let search = ToolbarSearch::new("toolbar-search", "Search", "Search", action.clone())
            .with_width_class("toolbar-w-40")
            .with_size(self.size)
            .with_action_state(SERVER)
            .render(&self.search, enabled);
        let market = ToolbarSelect::new(
            "toolbar-market",
            "Market",
            "Market",
            action.clone(),
            sample_options(&MARKETS),
        )
        .with_width_class("toolbar-w-32")
        .with_size(self.size)
        .with_action_state(SERVER)
        .render(self.market.selected(), self.market.is_open(), enabled);
        let order_status = ToolbarCombobox::new(
            "toolbar-order-status",
            "Order status",
            action.clone(),
            sample_options(&ORDER_STATUSES),
        )
        .with_query_label("Filter order status")
        .with_width_class("toolbar-w-40")
        .with_size(self.size)
        .with_action_state(SERVER)
        .render(
            self.order_status.selected(),
            self.order_status.is_open(),
            self.order_status.query(),
            enabled,
        );
        let refresh = ToolbarButton::new("toolbar-refresh", "Refresh", action.clone())
            .with_icon("/explorer-media/rotate-cw.svg")
            .with_size(self.size)
            .with_action_state(SERVER);
        let configure =
            ToolbarButton::new("toolbar-configure-columns", "Configure columns", action)
                .with_icon("/explorer-media/settings-2.svg")
                .with_size(self.size)
                .with_action_state(SERVER);

        Toolbar::new("toolbar-mixed", "Mixed controls toolbar")
            .with_size(self.size)
            .with_item(search)
            .with_item(market)
            .with_item(order_status)
            .with_spacer("toolbar-mixed-spacer")
            .with_toolbar_button(refresh, enabled)
            .with_toolbar_button(configure, enabled)
            .render()
    }
}

fn change_size_menu<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    site: Site,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    if !matches!(event.event_name.as_str(), "tap" | "click") {
        return None;
    }
    if site.owns(document, "toolbar-size", event) {
        let state = &mut document.panel_state.settings_samples.toolbar;
        let next = !state.size_menu_open;
        state.close_all_popups();
        state.size_menu_open = next;
        return Some(site.replace::<SERVER>(ctx, document, "Toolbar"));
    }
    if site.owns(document, "toolbar-option-disabled", event) {
        let state = &mut document.panel_state.settings_samples.toolbar;
        if !state.size_menu_open {
            return Some(Err(input_error("Open the toolbar size menu first")));
        }
        state.disabled = !state.disabled;
        state.close_all_popups();
        return Some(site.replace::<SERVER>(ctx, document, "Toolbar"));
    }
    for &(scale, id) in &SIZES {
        if site.owns(document, id, event) {
            let state = &mut document.panel_state.settings_samples.toolbar;
            if !state.size_menu_open {
                return Some(Err(input_error("Open the toolbar size menu first")));
            }
            state.size = scale;
            state.close_all_popups();
            return Some(site.replace::<SERVER>(ctx, document, "Toolbar"));
        }
    }
    None
}

fn change_pickers<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    site: Site,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    let name = event.event_name.as_str();
    let input = event.input_value.as_str();

    if matches!(name, "tap" | "click") && site.owns(document, "toolbar-font-trigger", event) {
        let open = match input {
            "open" => true,
            "close" => false,
            _ => return Some(Err(input_error("Open or close the font picker"))),
        };
        let state = &mut document.panel_state.settings_samples.toolbar;
        state.close_all_popups();
        let _ = state.font.set_open(open);
        return Some(site.replace::<SERVER>(ctx, document, "Toolbar"));
    }
    for &(key, _) in &FONTS {
        if matches!(name, "tap" | "click" | "change")
            && site.owns(document, &format!("toolbar-font-{key}"), event)
        {
            let state = &mut document.panel_state.settings_samples.toolbar;
            if !state.font.is_open() {
                return Some(Err(input_error("Open the font menu first")));
            }
            state.font.choose(key);
            return Some(site.replace::<SERVER>(ctx, document, "Toolbar"));
        }
    }

    if matches!(name, "tap" | "click") && site.owns(document, "toolbar-market-trigger", event) {
        let open = match input {
            "open" => true,
            "close" => false,
            _ => return Some(Err(input_error("Open or close the market picker"))),
        };
        let state = &mut document.panel_state.settings_samples.toolbar;
        state.close_all_popups();
        let _ = state.market.set_open(open);
        return Some(site.replace::<SERVER>(ctx, document, "Toolbar"));
    }
    for &(key, _) in &MARKETS {
        if matches!(name, "tap" | "click" | "change")
            && site.owns(document, &format!("toolbar-market-{key}"), event)
        {
            let state = &mut document.panel_state.settings_samples.toolbar;
            if !state.market.is_open() {
                return Some(Err(input_error("Open the market menu first")));
            }
            state.market.choose(key);
            return Some(site.replace::<SERVER>(ctx, document, "Toolbar"));
        }
    }

    change_order_status::<SERVER, _>(ctx, document, site, event)
}

fn change_order_status<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    site: Site,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    let name = event.event_name.as_str();
    let input = event.input_value.as_str();

    if matches!(name, "tap" | "click") && site.owns(document, "toolbar-order-status-trigger", event)
    {
        let open = match input {
            "open" => true,
            "close" => false,
            _ => return Some(Err(input_error("Open or close the order status picker"))),
        };
        let state = &mut document.panel_state.settings_samples.toolbar;
        state.close_all_popups();
        state.order_status.set_open(open);
        return Some(site.replace::<SERVER>(ctx, document, "Toolbar"));
    }
    if name == "change" && site.owns(document, "toolbar-order-status-query", event) {
        let state = &mut document.panel_state.settings_samples.toolbar;
        if !state.order_status.is_open() {
            return Some(Err(input_error("Open the order status menu first")));
        }
        state.order_status.set_query(input);
        return Some(replace_sample_target::<SERVER>(
            ctx,
            document,
            "Toolbar",
            site,
            "toolbar-order-status-results",
        ));
    }
    if name == "submit" && site.owns(document, "toolbar-order-status-query", event) {
        let state = &mut document.panel_state.settings_samples.toolbar;
        if !state.order_status.is_open() {
            return Some(Err(input_error("Open the order status menu first")));
        }
        let _ = state
            .order_status
            .confirm_first(&sample_options(&ORDER_STATUSES));
        return Some(site.replace::<SERVER>(ctx, document, "Toolbar"));
    }
    for &(key, _) in &ORDER_STATUSES {
        if matches!(name, "tap" | "click" | "change")
            && site.owns(document, &format!("toolbar-order-status-{key}"), event)
        {
            let state = &mut document.panel_state.settings_samples.toolbar;
            if !state.order_status.is_open() {
                return Some(Err(input_error("Open the order status menu first")));
            }
            state.order_status.choose(key);
            return Some(site.replace::<SERVER>(ctx, document, "Toolbar"));
        }
    }
    None
}

/// Dispatch Explorer events for the Toolbar showcase to `foundation_ui` toolbar state.
pub(super) fn change<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    let Ok(site) = Site::for_panel(document, "Toolbar") else {
        return None;
    };
    if let Some(result) = change_size_menu::<SERVER, _>(ctx, document, site, event) {
        return Some(result);
    }

    if document.panel_state.settings_samples.toolbar.disabled {
        let owns_any = NOOP_COMMANDS
            .iter()
            .copied()
            .chain([
                "toolbar-bold",
                "toolbar-italic",
                "toolbar-underline",
                "toolbar-font-trigger",
                "toolbar-search",
                "toolbar-market-trigger",
                "toolbar-order-status-trigger",
                "toolbar-order-status-query",
            ])
            .any(|id| site.owns(document, id, event));
        return owns_any.then(|| Err(input_error("The toolbar is disabled")));
    }

    let name = event.event_name.as_str();
    let input = event.input_value.as_str();

    if matches!(name, "tap" | "click")
        && NOOP_COMMANDS
            .iter()
            .any(|&id| site.owns(document, id, event))
    {
        return Some(Ok(()));
    }

    if name == "change" {
        for id in ["toolbar-bold", "toolbar-italic", "toolbar-underline"] {
            if site.owns(document, id, event) {
                let Ok(checked) = input.parse::<bool>() else {
                    return Some(Err(input_error("Use a Boolean checked value")));
                };
                document
                    .panel_state
                    .settings_samples
                    .toolbar
                    .formatting
                    .set(id, checked);
                return Some(site.replace::<SERVER>(ctx, document, "Toolbar"));
            }
        }
    }

    if name == "change" && site.owns(document, "toolbar-search", event) {
        input.clone_into(&mut document.panel_state.settings_samples.toolbar.search);
        return Some(site.refresh::<SERVER>(ctx, document, "Toolbar", &["toolbar-search"]));
    }

    change_pickers::<SERVER, _>(ctx, document, site, event)
}

fn rename_id(node: &mut Html, from: &str, to: &'static str) {
    if let Some((_, value)) = node
        .attributes
        .iter_mut()
        .find(|(attr, value)| attr.name() == Some("id") && value.as_ref() == from)
    {
        *value = to.into();
        return;
    }
    for child in &mut node.children {
        rename_id(child, from, to);
    }
}
