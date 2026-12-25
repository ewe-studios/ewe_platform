//! Reusable `Toolbar` and `ToolbarGroup` components and state machines.

use alloc::{
    borrow::{Cow, ToOwned},
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use foundation_ui_traits::{Html, HtmlText};

use super::{
    navigation::{Separator, SeparatorAxis},
    overlays::{Popover, PopoverPlacement},
    visuals::Icon,
    Button, TextInput, Toggle,
};

/// Visual density shared across a toolbar row and its child controls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolbarSize {
    XSmall,
    Small,
    #[default]
    Medium,
}

impl ToolbarSize {
    /// Return the English display label for this toolbar density.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::XSmall => "XSmall",
            Self::Small => "Small",
            Self::Medium => "Medium",
        }
    }

    /// Return the utility class applied to a toolbar container at this density.
    #[must_use]
    pub const fn bar_class(self) -> &'static str {
        match self {
            Self::XSmall => "toolbar-bar-xsmall",
            Self::Small => "toolbar-bar-small",
            Self::Medium => "toolbar-bar-medium",
        }
    }

    /// Return the utility class applied to toolbar controls at this density.
    #[must_use]
    pub const fn item_class(self) -> &'static str {
        match self {
            Self::XSmall => "toolbar-item-xsmall",
            Self::Small => "toolbar-item-small",
            Self::Medium => "toolbar-item-medium",
        }
    }

    /// Return the square icon size in logical pixels for this density.
    #[must_use]
    pub const fn icon_size(self) -> u8 {
        match self {
            Self::XSmall => 12,
            Self::Small => 14,
            Self::Medium => 16,
        }
    }
}

/// One selectable option in a toolbar select or combobox control.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolbarOption {
    value: Cow<'static, str>,
    label: HtmlText,
}

impl ToolbarOption {
    /// Create a toolbar option with a stable value and visible label.
    #[must_use]
    pub fn new(value: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }

    /// Return the option value.
    #[must_use]
    pub fn value(&self) -> &str {
        self.value.as_ref()
    }

    /// Return the visible option label.
    #[must_use]
    pub fn label(&self) -> &str {
        self.label.as_ref()
    }
}

/// Independent pressed states for a set of named toggles in a toolbar group.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToolbarToggleGroupState {
    pressed: Vec<Cow<'static, str>>,
}

impl ToolbarToggleGroupState {
    /// Create a toggle group state with the given initially pressed control identifiers.
    #[must_use]
    pub fn with_pressed(ids: impl IntoIterator<Item = impl Into<Cow<'static, str>>>) -> Self {
        let mut state = Self::default();
        for id in ids {
            state.set(id, true);
        }
        state
    }

    /// Return true when the named toggle is pressed.
    #[must_use]
    pub fn is_pressed(&self, id: &str) -> bool {
        self.pressed.iter().any(|item| item.as_ref() == id)
    }

    /// Set the pressed state for one toggle without affecting sibling toggles.
    pub fn set(&mut self, id: impl Into<Cow<'static, str>>, pressed: bool) {
        let id = id.into();
        if pressed {
            if !self.is_pressed(id.as_ref()) {
                self.pressed.push(id);
            }
        } else {
            self.pressed.retain(|item| item.as_ref() != id.as_ref());
        }
    }

    /// Invert the pressed state of one toggle without affecting sibling toggles.
    pub fn toggle(&mut self, id: impl Into<Cow<'static, str>>) {
        let id = id.into();
        let next = !self.is_pressed(id.as_ref());
        self.set(id, next);
    }
}

/// Controlled selection and popup state for a toolbar select control.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToolbarSelectState {
    selected: Option<String>,
    open: bool,
}

impl ToolbarSelectState {
    /// Create a select state with an initial selected value.
    #[must_use]
    pub fn with_selected(value: impl Into<String>) -> Self {
        Self {
            selected: Some(value.into()),
            open: false,
        }
    }

    /// Return the current selected value, if any.
    #[must_use]
    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    /// Return true when the select popup is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Open or close the popup according to a trigger action value.
    #[must_use]
    pub fn set_open(&mut self, open: bool) -> bool {
        self.open = open;
        self.open
    }

    /// Commit a new selected value and close the popup.
    pub fn choose(&mut self, value: impl Into<String>) {
        self.selected = Some(value.into());
        self.open = false;
    }

    /// Close the popup while preserving the selected value.
    pub fn close(&mut self) {
        self.open = false;
    }
}

/// Controlled selection, popup, and filter query state for a toolbar combobox.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToolbarComboboxState {
    selected: Option<String>,
    open: bool,
    query: String,
}

impl ToolbarComboboxState {
    /// Return the current selected value, if any.
    #[must_use]
    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    /// Return true when the combobox popup is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Return the current filter query inside the combobox popup.
    #[must_use]
    pub fn query(&self) -> &str {
        self.query.as_str()
    }

    /// Open or close the popup and reset the filter query.
    pub fn set_open(&mut self, open: bool) {
        self.open = open;
        self.query.clear();
    }

    /// Update the filter query without changing the committed selection.
    pub fn set_query(&mut self, query: &str) {
        query.clone_into(&mut self.query);
    }

    /// Commit the selected value, close the popup, and clear the filter query.
    pub fn choose(&mut self, value: impl Into<String>) {
        self.selected = Some(value.into());
        self.open = false;
        self.query.clear();
    }

    /// Close the popup and clear the filter query while preserving the selection.
    pub fn close(&mut self) {
        self.open = false;
        self.query.clear();
    }

    /// Return options whose visible label matches the current filter query.
    #[must_use]
    pub fn matching<'a>(&self, options: &'a [ToolbarOption]) -> Vec<&'a ToolbarOption> {
        let needle = self.query.to_lowercase();
        options
            .iter()
            .filter(|option| option.label().to_lowercase().contains(&needle))
            .collect()
    }

    /// Confirm the first matching option, close the popup, and return true when a match existed.
    pub fn confirm_first(&mut self, options: &[ToolbarOption]) -> bool {
        let Some(first) = self.matching(options).first().copied() else {
            return false;
        };
        self.choose(first.value().to_owned());
        true
    }
}

fn decorative_icon(id: String, src: &str, size: u8, extra_classes: &str) -> Html {
    let classes = if extra_classes.is_empty() {
        "icon-tint decorative-icon".to_string()
    } else {
        format!("icon-tint decorative-icon {extra_classes}")
    };
    let mut image = Icon::new(id, "")
        .with_utility_classes(classes)
        .render(src.to_string());
    for dim in ["width", "height"] {
        image.attributes.push((dim.into(), size.to_string().into()));
    }
    image
}

/// A named toolbar command button with optional icon and optional visible caption.
#[derive(Clone, Debug)]
pub struct ToolbarButton {
    name: Cow<'static, str>,
    label: HtmlText,
    caption: Option<HtmlText>,
    icon: Option<Cow<'static, str>>,
    action: Cow<'static, str>,
    size: ToolbarSize,
    attach_state: bool,
}

impl ToolbarButton {
    /// Create a toolbar command button with an identifier, accessible label, and tap action.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            caption: None,
            icon: None,
            action: action.into(),
            size: ToolbarSize::Medium,
            attach_state: false,
        }
    }

    /// Set the leading or icon-only image source path.
    #[must_use]
    pub fn with_icon(mut self, src: impl Into<Cow<'static, str>>) -> Self {
        self.icon = Some(src.into());
        self
    }

    /// Show a visible text caption beside the icon. Omit this for an icon-only button.
    #[must_use]
    pub fn with_caption(mut self, caption: impl Into<HtmlText>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Set the toolbar density for this button.
    #[must_use]
    pub const fn with_size(mut self, size: ToolbarSize) -> Self {
        self.size = size;
        self
    }

    /// Attach the receiving view state to tap events when true.
    #[must_use]
    pub const fn with_action_state(mut self, attach: bool) -> Self {
        self.attach_state = attach;
        self
    }

    /// Render the button with its enabled state and density classes.
    #[must_use]
    pub fn render(&self, enabled: bool) -> Html {
        let base_class = if self.caption.is_some() {
            "toolbar-cmd"
        } else {
            "toolbar-icon-btn"
        };
        let mut classes = format!("{base_class} center-face {}", self.size.item_class());
        if !enabled {
            classes.push_str(" toolbar-cmd-disabled");
        }
        let icon_classes = if enabled {
            "toolbar-btn-icon"
        } else {
            "toolbar-btn-icon toolbar-btn-icon-disabled"
        };
        let label_classes = if enabled {
            "toolbar-cmd-label"
        } else {
            "toolbar-cmd-label toolbar-cmd-label-disabled"
        };
        let mut button = Button::new(self.name.clone(), self.label.clone(), self.action.clone())
            .with_value(self.name.clone())
            .with_utility_classes(classes);
        if self.attach_state {
            button = button.with_action_state();
        }
        let icon_size = self.size.icon_size();
        match (&self.icon, &self.caption) {
            (Some(src), Some(caption)) => {
                let mut row = Html::view_element(
                    "Stack",
                    vec![
                        ("axis".into(), "horizontal".into()),
                        ("align".into(), "center".into()),
                        ("spacing".into(), "4".into()),
                    ],
                    false,
                );
                row.children.push(decorative_icon(
                    format!("{}-icon", self.name),
                    src.as_ref(),
                    icon_size,
                    icon_classes,
                ));
                let mut text = Html::view_element(
                    "Text",
                    vec![
                        ("id".into(), format!("{}-label", self.name).into()),
                        ("class".into(), label_classes.into()),
                    ],
                    false,
                );
                let mut content = Html::new();
                content.text = Some(caption.clone());
                text.children.push(content);
                row.children.push(text);
                button.render_with_content(row, enabled)
            }
            (Some(src), None) => button.render_with_content(
                decorative_icon(
                    format!("{}-icon", self.name),
                    src.as_ref(),
                    icon_size,
                    icon_classes,
                ),
                enabled,
            ),
            (None, _) => button.render(enabled),
        }
    }
}

/// A toggle command styled for a toolbar row with separate accessible name and visible text.
#[derive(Clone, Debug)]
pub struct ToolbarToggle {
    name: Cow<'static, str>,
    label: HtmlText,
    text: HtmlText,
    action: Cow<'static, str>,
    size: ToolbarSize,
    attach_state: bool,
}

impl ToolbarToggle {
    /// Create a toolbar toggle with its identifier, accessible name, visible text, and action.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        text: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            text: text.into(),
            action: action.into(),
            size: ToolbarSize::Medium,
            attach_state: false,
        }
    }

    /// Set the toolbar density for this toggle.
    #[must_use]
    pub const fn with_size(mut self, size: ToolbarSize) -> Self {
        self.size = size;
        self
    }

    /// Attach the receiving view state to change events when true.
    #[must_use]
    pub const fn with_action_state(mut self, attach: bool) -> Self {
        self.attach_state = attach;
        self
    }

    /// Render the toggle with its pressed and enabled states.
    #[must_use]
    pub fn render(&self, pressed: bool, enabled: bool) -> Html {
        let mut classes = format!("toolbar-toggle center-face {}", self.size.item_class());
        if pressed {
            classes.push_str(" toolbar-toggle-pressed");
        }
        if !enabled {
            classes.push_str(" toolbar-toggle-disabled");
        }
        let mut toggle = Toggle::new(self.name.clone(), self.label.clone(), self.action.clone())
            .with_text(self.text.clone())
            .with_utility_classes(classes);
        if self.attach_state {
            toggle = toggle.with_action_state();
        }
        toggle.render(pressed, enabled)
    }
}

/// A search input styled to share a toolbar row's height and density.
#[derive(Clone, Debug)]
pub struct ToolbarSearch {
    name: Cow<'static, str>,
    label: HtmlText,
    placeholder: HtmlText,
    action: Cow<'static, str>,
    icon: Cow<'static, str>,
    width_class: Cow<'static, str>,
    size: ToolbarSize,
    attach_state: bool,
}

impl ToolbarSearch {
    /// Create a toolbar search field with its identifier, accessible label, placeholder, and action.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        placeholder: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            placeholder: placeholder.into(),
            action: action.into(),
            icon: Cow::Borrowed("/explorer-media/search.svg"),
            width_class: Cow::Borrowed("toolbar-w-40"),
            size: ToolbarSize::Medium,
            attach_state: false,
        }
    }

    /// Override the leading search icon source path.
    #[must_use]
    pub fn with_icon(mut self, src: impl Into<Cow<'static, str>>) -> Self {
        self.icon = src.into();
        self
    }

    /// Override the width utility class.
    #[must_use]
    pub fn with_width_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.width_class = class.into();
        self
    }

    /// Set the toolbar density for this search field.
    #[must_use]
    pub const fn with_size(mut self, size: ToolbarSize) -> Self {
        self.size = size;
        self
    }

    /// Attach the receiving view state to change events when true.
    #[must_use]
    pub const fn with_action_state(mut self, attach: bool) -> Self {
        self.attach_state = attach;
        self
    }

    /// Render the search container with its leading icon and input value.
    #[must_use]
    pub fn render(&self, query: &str, enabled: bool) -> Html {
        let item_class = self.size.item_class();
        let mut field = TextInput::search(self.name.clone(), self.label.clone())
            .with_placeholder(self.placeholder.clone())
            .with_utility_classes(format!("toolbar-search-input {item_class}"))
            .with_change(self.action.clone());
        if self.attach_state {
            field = field.with_action_state();
        }
        let input = field.render_enabled(query.to_string(), enabled);
        let box_classes = if enabled {
            format!("toolbar-search-box {} {item_class}", self.width_class)
        } else {
            format!(
                "toolbar-search-box {} {item_class} toolbar-search-box-disabled",
                self.width_class
            )
        };
        let icon_classes = if enabled {
            "kit-combo-icon"
        } else {
            "kit-combo-icon toolbar-search-icon-disabled"
        };
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-box", self.name).into()),
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("spacing".into(), "6".into()),
                ("class".into(), box_classes.into()),
            ],
            false,
        );
        container.children.push(decorative_icon(
            format!("{}-icon", self.name),
            self.icon.as_ref(),
            self.size.icon_size(),
            icon_classes,
        ));
        container.children.push(input);
        container
    }
}

/// A select dropdown styled for a toolbar row with its own anchored popup.
#[derive(Clone, Debug)]
pub struct ToolbarSelect {
    name: Cow<'static, str>,
    label: HtmlText,
    placeholder: HtmlText,
    action: Cow<'static, str>,
    options: Vec<ToolbarOption>,
    chevron_icon: Cow<'static, str>,
    width_class: Cow<'static, str>,
    size: ToolbarSize,
    attach_state: bool,
}

impl ToolbarSelect {
    /// Create a toolbar select control with its identifier, accessible label, placeholder, action, and options.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        placeholder: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
        options: Vec<ToolbarOption>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            placeholder: placeholder.into(),
            action: action.into(),
            options,
            chevron_icon: Cow::Borrowed("/explorer-media/chevron-down.svg"),
            width_class: Cow::Borrowed("toolbar-w-40"),
            size: ToolbarSize::Medium,
            attach_state: false,
        }
    }

    /// Override the trailing chevron icon source path.
    #[must_use]
    pub fn with_chevron_icon(mut self, src: impl Into<Cow<'static, str>>) -> Self {
        self.chevron_icon = src.into();
        self
    }

    /// Override the width utility class.
    #[must_use]
    pub fn with_width_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.width_class = class.into();
        self
    }

    /// Set the toolbar density for this select control.
    #[must_use]
    pub const fn with_size(mut self, size: ToolbarSize) -> Self {
        self.size = size;
        self
    }

    /// Attach the receiving view state to trigger and option events when true.
    #[must_use]
    pub const fn with_action_state(mut self, attach: bool) -> Self {
        self.attach_state = attach;
        self
    }

    /// Render the select trigger and, when open and enabled, its option menu.
    #[must_use]
    pub fn render(&self, selected: Option<&str>, open: bool, enabled: bool) -> Html {
        let open = open && enabled;
        let selected_label = selected
            .and_then(|value| self.options.iter().find(|opt| opt.value() == value))
            .map(|opt| opt.label.clone());
        let muted = selected_label.is_none();
        let display = selected_label.unwrap_or_else(|| self.placeholder.clone());
        let trigger_id = format!("{}-trigger", self.name);
        let face = picker_trigger_face(
            &self.name,
            display.clone(),
            muted,
            self.chevron_icon.as_ref(),
        );
        let mut trigger_classes = format!(
            "toolbar-picker-trigger {} {}",
            self.width_class,
            self.size.item_class()
        );
        if !enabled {
            trigger_classes.push_str(" toolbar-picker-trigger-disabled");
        }
        let mut trigger_btn =
            Button::new(trigger_id.clone(), display, self.action.clone())
                .with_value(if open { "close" } else { "open" })
                .with_utility_classes(trigger_classes);
        if self.attach_state {
            trigger_btn = trigger_btn.with_action_state();
        }
        let mut props = vec![
            ("id".into(), self.name.clone().into()),
            ("a11y_label".into(), self.label.clone()),
            (
                "expanded".into(),
                if open { "true" } else { "false" }.into(),
            ),
            (
                "enabled".into(),
                if enabled { "true" } else { "false" }.into(),
            ),
            (
                "class".into(),
                format!("toolbar-picker {}", self.width_class).into(),
            ),
        ];
        if let Some(value) = selected {
            props.push(("value".into(), value.to_string().into()));
        }
        let mut control = Html::view_element("Select", props, false);
        control.children.push(trigger_btn.render_with_content(face, enabled));
        if open {
            let mut body = Html::view_element("Stack", Vec::new(), false);
            for option in &self.options {
                let mut item = Button::new(
                    format!("{}-{}", self.name, option.value()),
                    option.label.clone(),
                    self.action.clone(),
                )
                .with_value(option.value.clone())
                .with_selected(selected == Some(option.value()))
                .with_utility_classes(
                    "menu-item accordion-option avatar-choice selected-face toolbar-menu-option",
                );
                if self.attach_state {
                    item = item.with_action_state();
                }
                body.children.push(item.render(true));
            }
            let mut popover = Popover::new(format!("{}-menu", self.name), self.label.clone())
                .with_anchor(trigger_id)
                .with_placement(PopoverPlacement::BottomLeft)
                .with_utility_classes(
                    "menu-entries button-demo-menu toolbar-menu popup-dropdown popup-gap-4",
                );
            popover.open();
            if let Some(mut menu) = popover.render(body) {
                if let Some(inner) = menu.children.pop() {
                    menu.children = inner.children;
                }
                menu.attributes.push(("spacing".into(), "0".into()));
                control.children.push(menu);
            }
        }
        control
    }
}

/// A searchable combobox styled for a toolbar row with live filtering and Enter confirmation.
#[derive(Clone, Debug)]
pub struct ToolbarCombobox {
    name: Cow<'static, str>,
    label: HtmlText,
    placeholder: HtmlText,
    query_label: HtmlText,
    query_placeholder: HtmlText,
    action: Cow<'static, str>,
    options: Vec<ToolbarOption>,
    chevron_icon: Cow<'static, str>,
    width_class: Cow<'static, str>,
    size: ToolbarSize,
    attach_state: bool,
}

impl ToolbarCombobox {
    /// Create a toolbar combobox with its identifier, accessible label, action, and options.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
        options: Vec<ToolbarOption>,
    ) -> Self {
        let label = label.into();
        Self {
            name: name.into(),
            placeholder: label.clone(),
            label,
            query_label: HtmlText::from("Filter options"),
            query_placeholder: HtmlText::from("Search..."),
            action: action.into(),
            options,
            chevron_icon: Cow::Borrowed("/explorer-media/chevron-down.svg"),
            width_class: Cow::Borrowed("toolbar-w-40"),
            size: ToolbarSize::Medium,
            attach_state: false,
        }
    }

    /// Override the closed trigger placeholder shown when no option is selected.
    #[must_use]
    pub fn with_placeholder(mut self, placeholder: impl Into<HtmlText>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Set the accessible label for the popup filter field.
    #[must_use]
    pub fn with_query_label(mut self, label: impl Into<HtmlText>) -> Self {
        self.query_label = label.into();
        self
    }

    /// Set the placeholder text for the popup filter field.
    #[must_use]
    pub fn with_query_placeholder(mut self, placeholder: impl Into<HtmlText>) -> Self {
        self.query_placeholder = placeholder.into();
        self
    }

    /// Override the trailing chevron icon source path.
    #[must_use]
    pub fn with_chevron_icon(mut self, src: impl Into<Cow<'static, str>>) -> Self {
        self.chevron_icon = src.into();
        self
    }

    /// Override the width utility class.
    #[must_use]
    pub fn with_width_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.width_class = class.into();
        self
    }

    /// Set the toolbar density for this combobox.
    #[must_use]
    pub const fn with_size(mut self, size: ToolbarSize) -> Self {
        self.size = size;
        self
    }

    /// Attach the receiving view state to trigger, query, and option events when true.
    #[must_use]
    pub const fn with_action_state(mut self, attach: bool) -> Self {
        self.attach_state = attach;
        self
    }

    /// Return the configured options slice.
    #[must_use]
    pub fn options(&self) -> &[ToolbarOption] {
        &self.options
    }

    /// Render only the filtered results container for targeted partial updates.
    #[must_use]
    pub fn render_results(&self, selected: Option<&str>, query: &str) -> Html {
        let needle = query.to_lowercase();
        let mut results = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-results", self.name).into()),
                ("spacing".into(), "0".into()),
            ],
            false,
        );
        for (index, option) in self
            .options
            .iter()
            .filter(|option| option.label().to_lowercase().contains(&needle))
            .enumerate()
        {
            let mut classes =
                "menu-item accordion-option avatar-choice selected-face toolbar-menu-option"
                    .to_string();
            if index == 0 {
                classes.push_str(" kit-combo-highlight");
            }
            let mut item = Button::new(
                format!("{}-{}", self.name, option.value()),
                option.label.clone(),
                self.action.clone(),
            )
            .with_value(option.value.clone())
            .with_selected(selected == Some(option.value()))
            .with_utility_classes(classes);
            if self.attach_state {
                item = item.with_action_state();
            }
            results.children.push(item.render(true));
        }
        results
    }

    /// Render the combobox trigger and, when open and enabled, its filter input and matching choices.
    #[must_use]
    pub fn render(&self, selected: Option<&str>, open: bool, query: &str, enabled: bool) -> Html {
        let open = open && enabled;
        let selected_label = selected
            .and_then(|value| self.options.iter().find(|opt| opt.value() == value))
            .map(|opt| opt.label.clone());
        let muted = selected_label.is_none();
        let display = selected_label.unwrap_or_else(|| self.placeholder.clone());
        let trigger_a11y = if display.as_ref().is_empty() {
            self.label.clone()
        } else {
            display.clone()
        };
        let trigger_id = format!("{}-trigger", self.name);
        let face = picker_trigger_face(&self.name, display, muted, self.chevron_icon.as_ref());
        let mut trigger_classes = format!(
            "toolbar-picker-trigger {} {}",
            self.width_class,
            self.size.item_class()
        );
        if !enabled {
            trigger_classes.push_str(" toolbar-picker-trigger-disabled");
        }
        let mut trigger_btn =
            Button::new(trigger_id.clone(), trigger_a11y, self.action.clone())
                .with_value(if open { "close" } else { "open" })
                .with_utility_classes(trigger_classes);
        if self.attach_state {
            trigger_btn = trigger_btn.with_action_state();
        }
        let mut props = vec![
            ("id".into(), self.name.clone().into()),
            ("a11y_label".into(), self.label.clone()),
            (
                "expanded".into(),
                if open { "true" } else { "false" }.into(),
            ),
            (
                "enabled".into(),
                if enabled { "true" } else { "false" }.into(),
            ),
            (
                "class".into(),
                format!("toolbar-picker {}", self.width_class).into(),
            ),
        ];
        if let Some(value) = selected {
            props.push(("value".into(), value.to_string().into()));
        }
        let mut control = Html::view_element("Combobox", props, false);
        control.children.push(trigger_btn.render_with_content(face, enabled));
        if open {
            let query_class = if query.is_empty() {
                "kit-combo-search toolbar-combobox-search focus-on-update"
            } else {
                "kit-combo-search toolbar-combobox-search"
            };
            let mut query_field =
                TextInput::search(format!("{}-query", self.name), self.query_label.clone())
                    .with_placeholder(self.query_placeholder.clone())
                    .with_utility_classes(query_class)
                    .with_change(self.action.clone())
                    .with_submit(self.action.clone());
            if self.attach_state {
                query_field = query_field.with_action_state();
            }
            let query_input = query_field.render(query.to_string());
            let mut body = Html::view_element("Stack", Vec::new(), false);
            body.children.push(query_input);
            body.children.push(self.render_results(selected, query));
            let mut popover = Popover::new(format!("{}-menu", self.name), self.label.clone())
                .with_anchor(trigger_id)
                .with_placement(PopoverPlacement::BottomLeft)
                .with_utility_classes(
                    "menu-entries button-demo-menu toolbar-menu popup-dropdown popup-gap-4",
                );
            popover.open();
            if let Some(mut menu) = popover.render(body) {
                if let Some(inner) = menu.children.pop() {
                    menu.children = inner.children;
                }
                menu.attributes.push(("spacing".into(), "4".into()));
                control.children.push(menu);
            }
        }
        control
    }
}

fn picker_trigger_face(prefix: &str, display: HtmlText, muted: bool, chevron_icon: &str) -> Html {
    let mut face = Html::view_element(
        "Stack",
        vec![
            ("axis".into(), "horizontal".into()),
            ("align".into(), "center".into()),
            ("class".into(), "kit-combo-face".into()),
            ("spacing".into(), "4".into()),
        ],
        false,
    );
    let label_class = if muted {
        "toolbar-picker-label kit-combo-muted"
    } else {
        "toolbar-picker-label"
    };
    let mut label = Html::view_element(
        "Text",
        vec![
            ("id".into(), format!("{prefix}-label").into()),
            ("class".into(), label_class.into()),
        ],
        false,
    );
    let mut content = Html::new();
    content.text = Some(display);
    label.children.push(content);
    let fill = Html::view_element("Stack", vec![("class".into(), "kit-combo-fill".into())], false);
    let chevron = decorative_icon(
        format!("{prefix}-chevron"),
        chevron_icon,
        14,
        "kit-combo-icon",
    );
    face.children.extend([label, fill, chevron]);
    face
}

/// A named group of related toolbar controls with an accessible label.
#[derive(Clone, Debug)]
pub struct ToolbarGroup {
    name: Cow<'static, str>,
    label: HtmlText,
    visible_label: bool,
    vertical: bool,
    classes: Option<Cow<'static, str>>,
    items: Vec<Html>,
}

impl ToolbarGroup {
    /// Set the group identifier and accessible name.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            visible_label: false,
            vertical: false,
            classes: None,
            items: Vec::new(),
        }
    }

    /// Show or hide the group label as visible text before its controls.
    #[must_use]
    pub const fn with_visible_label(mut self, visible: bool) -> Self {
        self.visible_label = visible;
        self
    }

    /// Arrange group items along the vertical axis when true.
    #[must_use]
    pub const fn with_vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    /// Add utility classes to the rendered group container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.classes = Some(classes.into());
        self
    }

    /// Add a button command with its enabled state.
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "Keep the owned-value builder method signature."
    )]
    pub fn with_command(mut self, button: Button, enabled: bool) -> Self {
        self.items.push(button.render(enabled));
        self
    }

    /// Add a toolbar button with its enabled state.
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "Keep the owned-value builder method signature."
    )]
    pub fn with_toolbar_button(mut self, button: ToolbarButton, enabled: bool) -> Self {
        self.items.push(button.render(enabled));
        self
    }

    /// Add a toggle command with its pressed and enabled states.
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "Keep the owned-value builder method signature."
    )]
    pub fn with_toggle(mut self, toggle: Toggle, pressed: bool, enabled: bool) -> Self {
        self.items.push(toggle.render(pressed, enabled));
        self
    }

    /// Add a toolbar toggle with its pressed and enabled states.
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "Keep the owned-value builder method signature."
    )]
    pub fn with_toolbar_toggle(
        mut self,
        toggle: ToolbarToggle,
        pressed: bool,
        enabled: bool,
    ) -> Self {
        self.items.push(toggle.render(pressed, enabled));
        self
    }

    /// Add an arbitrary rendered control to the group.
    #[must_use]
    pub fn with_item(mut self, item: Html) -> Self {
        self.items.push(item);
        self
    }

    /// Add multiple rendered controls in order.
    #[must_use]
    pub fn with_items(mut self, items: impl IntoIterator<Item = Html>) -> Self {
        self.items.extend(items);
        self
    }

    /// Render the group container and keep each member in order.
    #[must_use]
    pub fn render(&self) -> Html {
        let class = match &self.classes {
            Some(extra) if !extra.is_empty() => format!("toolbar-group {extra}"),
            _ => "toolbar-group".to_string(),
        };
        let mut group = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("a11y_label".into(), self.label.clone()),
                (
                    "axis".into(),
                    if self.vertical {
                        "vertical"
                    } else {
                        "horizontal"
                    }
                    .into(),
                ),
                ("align".into(), "center".into()),
                ("class".into(), class.into()),
            ],
            false,
        );
        if self.visible_label {
            let mut heading = Html::view_element(
                "Text",
                vec![
                    ("id".into(), format!("{}-label", self.name).into()),
                    ("class".into(), "toolbar-group-label".into()),
                ],
                false,
            );
            let mut content = Html::new();
            content.text = Some(self.label.clone());
            heading.children.push(content);
            group.children.push(heading);
        }
        group.children.extend(self.items.iter().cloned());
        group
    }
}

/// A named toolbar whose commands and groups keep their own identities and enabled states.
#[derive(Clone, Debug)]
pub struct Toolbar {
    name: Cow<'static, str>,
    label: HtmlText,
    vertical: bool,
    size: Option<ToolbarSize>,
    classes: Option<Cow<'static, str>>,
    items: Vec<Html>,
}

impl Toolbar {
    /// Set the accessible name of the toolbar.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            vertical: false,
            size: None,
            classes: None,
            items: Vec::new(),
        }
    }

    /// Set the toolbar axis to vertical when true, or horizontal when false.
    #[must_use]
    pub const fn with_vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    /// Apply a standard toolbar density class to the bar container.
    #[must_use]
    pub const fn with_size(mut self, size: ToolbarSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Add utility classes to the rendered toolbar element.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.classes = Some(classes.into());
        self
    }

    /// Add a named command with its own availability.
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "Keep the owned-value builder method signature."
    )]
    pub fn with_command(mut self, button: Button, enabled: bool) -> Self {
        self.items.push(button.render(enabled));
        self
    }

    /// Add a toolbar button with its own availability.
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "Keep the owned-value builder method signature."
    )]
    pub fn with_toolbar_button(mut self, button: ToolbarButton, enabled: bool) -> Self {
        self.items.push(button.render(enabled));
        self
    }

    /// Add a named group of related toolbar controls.
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "Keep the owned-value builder method signature."
    )]
    pub fn with_group(mut self, group: ToolbarGroup) -> Self {
        self.items.push(group.render());
        self
    }

    /// Add a named visual separator between toolbar sections.
    #[must_use]
    pub fn with_separator(mut self, name: impl Into<Cow<'static, str>>) -> Self {
        let axis = if self.vertical {
            SeparatorAxis::Horizontal
        } else {
            SeparatorAxis::Vertical
        };
        self.items.push(
            Separator::new(name, axis, false)
                .with_utility_classes("toolbar-separator")
                .render(None),
        );
        self
    }

    /// Add a named flexible spacer that pushes later items to the trailing edge.
    #[must_use]
    pub fn with_spacer(mut self, name: impl Into<Cow<'static, str>>) -> Self {
        self.items.push(Html::view_element(
            "Stack",
            vec![
                ("id".into(), name.into().into()),
                ("class".into(), "toolbar-spacer".into()),
            ],
            false,
        ));
        self
    }

    /// Add an arbitrary rendered control to the toolbar.
    #[must_use]
    pub fn with_item(mut self, item: Html) -> Self {
        self.items.push(item);
        self
    }

    /// Render a toolbar and keep the caller's item order.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut props = vec![
            ("id".into(), self.name.clone().into()),
            ("a11y_label".into(), self.label.clone()),
            (
                "axis".into(),
                if self.vertical {
                    "vertical"
                } else {
                    "horizontal"
                }
                .into(),
            ),
            ("align".into(), "center".into()),
        ];
        let class = match (self.size, &self.classes) {
            (Some(size), Some(extra)) if !extra.is_empty() => {
                Some(format!("toolbar-bar {} {extra}", size.bar_class()))
            }
            (Some(size), _) => Some(format!("toolbar-bar {}", size.bar_class())),
            (None, Some(extra)) if !extra.is_empty() => Some(extra.to_string()),
            (None, _) => None,
        };
        if let Some(class) = class {
            props.push(("class".into(), class.into()));
        }
        let mut toolbar = Html::view_element("Toolbar", props, false);
        toolbar.children.extend(self.items.iter().cloned());
        toolbar
    }
}
