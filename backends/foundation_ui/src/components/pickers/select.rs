//! Controlled dropdown selection with search, groups, prefix titles, and sizing.

use alloc::{
    borrow::{Cow, ToOwned},
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::num::NonZeroU32;

use foundation_ui_traits::{Html, HtmlText};

use super::{sized_icon, DropdownMode, PickerPresentation};
use crate::components::{
    button::button_content_layout, overlays::Popover, Button, CancelButton, Radio, TextInput,
};

/// Height scale for a select trigger button.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SelectSize {
    /// Extra-small trigger height (24 logical pixels).
    XSmall,
    /// Small trigger height (28 logical pixels).
    Small,
    /// Standard trigger height (32 logical pixels).
    #[default]
    Medium,
    /// Large trigger height (44 logical pixels).
    Large,
}

impl SelectSize {
    /// Return the trigger height in logical pixels.
    #[must_use]
    pub const fn height(self) -> u32 {
        match self {
            Self::XSmall => 24,
            Self::Small => 28,
            Self::Medium => 32,
            Self::Large => 44,
        }
    }

    /// Return the display label for this size.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::XSmall => "XSmall",
            Self::Small => "Small",
            Self::Medium => "Medium",
            Self::Large => "Large",
        }
    }

    /// Return the trailing icon size in logical pixels for this scale.
    #[must_use]
    pub const fn icon_size(self) -> u8 {
        match self {
            Self::XSmall => 12,
            Self::Small | Self::Medium => 14,
            Self::Large => 16,
        }
    }

    /// Return the trigger utility class for this scale.
    #[must_use]
    pub const fn trigger_class(self) -> &'static str {
        match self {
            Self::XSmall => "select-size-xs",
            Self::Small => "select-size-sm",
            Self::Medium => "select-size-md",
            Self::Large => "select-size-lg",
        }
    }

    /// Return the option row utility class for this scale.
    #[must_use]
    pub const fn option_class(self) -> &'static str {
        match self {
            Self::XSmall => "select-option-xs radio-size-xsmall",
            Self::Small => "select-option-sm radio-size-small",
            Self::Medium => "select-option-md radio-size-small",
            Self::Large => "select-option-lg radio-size-medium",
        }
    }
}

/// Action names emitted by a controlled select control.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SelectActions {
    toggle: Cow<'static, str>,
    query: Cow<'static, str>,
    select: Cow<'static, str>,
    dismiss: Option<Cow<'static, str>>,
    clear: Option<Cow<'static, str>>,
}

impl SelectActions {
    /// Route every select event through one shared action name.
    #[must_use]
    pub fn single(action: impl Into<Cow<'static, str>>) -> Self {
        let action = action.into();
        Self {
            toggle: action.clone(),
            query: action.clone(),
            select: action,
            dismiss: None,
            clear: None,
        }
    }

    /// Bind opening, query edits, and option selection to separate actions.
    #[must_use]
    pub fn new(
        toggle: impl Into<Cow<'static, str>>,
        query: impl Into<Cow<'static, str>>,
        select: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            toggle: toggle.into(),
            query: query.into(),
            select: select.into(),
            dismiss: None,
            clear: None,
        }
    }

    /// Bind the optional dismiss button to a separate action.
    #[must_use]
    pub fn with_dismiss(mut self, action: impl Into<Cow<'static, str>>) -> Self {
        self.dismiss = Some(action.into());
        self
    }

    /// Bind the optional clear button to a separate action.
    #[must_use]
    pub fn with_clear(mut self, action: impl Into<Cow<'static, str>>) -> Self {
        self.clear = Some(action.into());
        self
    }

    fn dismiss_action(&self) -> &Cow<'static, str> {
        self.dismiss.as_ref().unwrap_or(&self.toggle)
    }

    fn clear_action(&self) -> &Cow<'static, str> {
        self.clear.as_ref().unwrap_or(&self.toggle)
    }
}

/// One selectable option in a select control.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SelectOption {
    value: Cow<'static, str>,
    label: HtmlText,
    trigger_label: Option<HtmlText>,
    description: Option<HtmlText>,
    enabled: bool,
}

impl SelectOption {
    /// Create an enabled option with a stable value and display label.
    #[must_use]
    pub fn new(value: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            trigger_label: None,
            description: None,
            enabled: true,
        }
    }

    /// Set whether users can select this option.
    #[must_use]
    pub const fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Override the label shown on the closed trigger when this option is active.
    #[must_use]
    pub fn with_trigger_label(mut self, label: impl Into<HtmlText>) -> Self {
        self.trigger_label = Some(label.into());
        self
    }

    /// Add secondary detail text shown below the option label in the popup.
    #[must_use]
    pub fn with_description(mut self, description: impl Into<HtmlText>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Return the stable option value.
    #[must_use]
    pub fn value(&self) -> &str {
        self.value.as_ref()
    }

    /// Return the visible option label.
    #[must_use]
    pub fn label(&self) -> &str {
        self.label.as_ref()
    }

    /// Return the optional secondary description text.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// Return true when this option is enabled.
    #[must_use]
    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn display_title(&self) -> &str {
        self.trigger_label
            .as_deref()
            .unwrap_or_else(|| self.label.as_ref())
    }
}

/// Named group of options rendered under an accessible heading.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SelectGroup {
    name: Cow<'static, str>,
    label: HtmlText,
    options: Vec<SelectOption>,
}

impl SelectGroup {
    /// Create a named group with a heading label and options.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        options: Vec<SelectOption>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            options,
        }
    }

    /// Return the stable group identifier suffix.
    #[must_use]
    pub fn name(&self) -> &str {
        self.name.as_ref()
    }

    /// Return the visible group heading text.
    #[must_use]
    pub fn label(&self) -> &str {
        self.label.as_ref()
    }

    /// Return the options in this group.
    #[must_use]
    pub fn options(&self) -> &[SelectOption] {
        &self.options
    }
}

/// Clear button configuration rendered beside an active selection.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SelectClearButton {
    id: Cow<'static, str>,
    label: HtmlText,
    icon: Cow<'static, str>,
    class: Cow<'static, str>,
}

impl SelectClearButton {
    /// Create a clear button configuration with an element identifier, label, and icon path.
    #[must_use]
    pub fn new(
        id: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        icon: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: icon.into(),
            class: Cow::Borrowed("input-gallery-clear"),
        }
    }

    /// Override the utility class applied to the clear button.
    #[must_use]
    pub fn with_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.class = class.into();
        self
    }
}

/// Dismiss button configuration rendered inside an open select popup.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SelectDismissButton {
    id: Cow<'static, str>,
    label: HtmlText,
    value: HtmlText,
}

impl SelectDismissButton {
    /// Create a dismiss button configuration with an identifier, label, and value.
    #[must_use]
    pub fn new(
        id: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        value: impl Into<HtmlText>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: value.into(),
        }
    }
}

/// Controlled selection, popup, and search query state for a `Select`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SelectState {
    selected: Option<String>,
    open: bool,
    query: String,
}

impl SelectState {
    /// Create a closed empty select state.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            selected: None,
            open: false,
            query: String::new(),
        }
    }

    /// Create a closed select state with an initial selected value.
    #[must_use]
    pub fn with_selected(value: impl Into<String>) -> Self {
        Self {
            selected: Some(value.into()),
            open: false,
            query: String::new(),
        }
    }

    /// Return the current selected option value, if any.
    #[must_use]
    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    /// Return true when the dropdown popup is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Return the current search query inside the popup.
    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Open the popup and clear any prior query.
    pub fn open(&mut self) {
        self.open = true;
        self.query.clear();
    }

    /// Close the popup and clear the query while keeping the selection.
    pub fn close(&mut self) {
        self.open = false;
        self.query.clear();
    }

    /// Toggle the popup state and clear the query.
    pub fn toggle(&mut self) {
        self.open = !self.open;
        self.query.clear();
    }

    /// Set the popup open flag and clear the query.
    pub fn set_open(&mut self, open: bool) {
        self.open = open;
        self.query.clear();
    }

    /// Update the popup filter query without changing the selection.
    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = query.into();
    }

    /// Commit a selected value, close the popup, and clear the query.
    pub fn choose(&mut self, value: impl Into<String>) {
        self.selected = Some(value.into());
        self.open = false;
        self.query.clear();
    }

    /// Clear the selected value, close the popup, and clear the query.
    pub fn clear(&mut self) {
        self.selected = None;
        self.open = false;
        self.query.clear();
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum SelectRowSizing {
    #[default]
    Fixed,
    Variable,
}

/// Configurable dropdown selector with optional search, groups, prefix titles, and sizing.
#[derive(Clone, Debug)]
pub struct Select {
    name: Cow<'static, str>,
    placeholder: HtmlText,
    actions: SelectActions,
    options: Vec<SelectOption>,
    groups: Vec<SelectGroup>,
    searchable: bool,
    row_sizing: SelectRowSizing,
    search_placeholder: HtmlText,
    search_icon: Cow<'static, str>,
    empty_label: HtmlText,
    popup_label: HtmlText,
    size: SelectSize,
    trigger_height: Option<u32>,
    trigger_width: Option<u32>,
    clear_trigger_width: Option<u32>,
    label_width: Option<u32>,
    menu_width: Option<u32>,
    option_width: Option<u32>,
    results_height: Option<NonZeroU32>,
    title_prefix: Option<HtmlText>,
    max_title_chars: Option<usize>,
    trigger_icon: Option<Cow<'static, str>>,
    trigger_icon_label: HtmlText,
    trigger_icon_size: Option<u8>,
    plain_trigger_when_selected: bool,
    trigger_class: Cow<'static, str>,
    disabled_trigger_class: Cow<'static, str>,
    trigger_face_class: Option<Cow<'static, str>>,
    clear_button: Option<SelectClearButton>,
    dismiss_button: Option<SelectDismissButton>,
    attach_state: bool,
    presentation: PickerPresentation,
}

impl Select {
    /// Create a select control with a name, placeholder prompt, actions, and flat options.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        placeholder: impl Into<HtmlText>,
        actions: SelectActions,
        options: Vec<SelectOption>,
    ) -> Self {
        Self {
            name: name.into(),
            placeholder: placeholder.into(),
            actions,
            options,
            groups: Vec::new(),
            searchable: false,
            row_sizing: SelectRowSizing::Fixed,
            search_placeholder: HtmlText::from("Search…"),
            search_icon: Cow::Borrowed("/explorer-media/select-search.svg"),
            empty_label: HtmlText::from("No Data"),
            popup_label: HtmlText::from("Options"),
            size: SelectSize::Medium,
            trigger_height: None,
            trigger_width: None,
            clear_trigger_width: None,
            label_width: None,
            menu_width: None,
            option_width: None,
            results_height: None,
            title_prefix: None,
            max_title_chars: None,
            trigger_icon: Some(Cow::Borrowed("/explorer-media/chevron-down.svg")),
            trigger_icon_label: HtmlText::from("ChevronDown"),
            trigger_icon_size: None,
            plain_trigger_when_selected: false,
            trigger_class: Cow::Borrowed("select-choice"),
            disabled_trigger_class: Cow::Borrowed("select-choice select-choice-muted"),
            trigger_face_class: None,
            clear_button: None,
            dismiss_button: None,
            attach_state: false,
            presentation: PickerPresentation::BuiltIn,
        }
    }

    /// Select built-in popup rendering or native operating system picker binding.
    #[must_use]
    pub const fn with_presentation(mut self, presentation: PickerPresentation) -> Self {
        self.presentation = presentation;
        self
    }

    /// Alias for [`Self::with_presentation`] using [`DropdownMode`].
    #[must_use]
    pub const fn with_mode(self, mode: DropdownMode) -> Self {
        self.with_presentation(mode)
    }

    /// Return the configured select presentation mode.
    #[must_use]
    pub const fn presentation(&self) -> PickerPresentation {
        self.presentation
    }

    /// Add one named option group to the select popup.
    #[must_use]
    pub fn with_group(mut self, group: SelectGroup) -> Self {
        self.groups.push(group);
        self
    }

    /// Replace all option groups on the select popup.
    #[must_use]
    pub fn with_groups(mut self, groups: Vec<SelectGroup>) -> Self {
        self.groups = groups;
        self
    }

    /// Enable or disable the `SearchInput` filter inside the open popup.
    #[must_use]
    pub const fn with_searchable(mut self, searchable: bool) -> Self {
        self.searchable = searchable;
        self
    }

    /// Size each option row to its own content so multi-line details wrap cleanly.
    #[must_use]
    pub const fn with_variable_item_height(mut self, variable: bool) -> Self {
        self.row_sizing = if variable {
            SelectRowSizing::Variable
        } else {
            SelectRowSizing::Fixed
        };
        self
    }

    /// Set the placeholder text shown in the popup search field.
    #[must_use]
    pub fn with_search_placeholder(mut self, placeholder: impl Into<HtmlText>) -> Self {
        self.search_placeholder = placeholder.into();
        self
    }

    /// Set the leading icon asset path shown in the popup search bar.
    #[must_use]
    pub fn with_search_icon(mut self, asset: impl Into<Cow<'static, str>>) -> Self {
        self.search_icon = asset.into();
        self
    }

    /// Set the text shown when no options match the filter or the list is empty.
    #[must_use]
    pub fn with_empty_label(mut self, label: impl Into<HtmlText>) -> Self {
        self.empty_label = label.into();
        self
    }

    /// Set the accessible label for the open popup surface.
    #[must_use]
    pub fn with_popup_label(mut self, label: impl Into<HtmlText>) -> Self {
        self.popup_label = label.into();
        self
    }

    /// Set the trigger height using a standard `SelectSize` scale.
    #[must_use]
    pub const fn with_size(mut self, size: SelectSize) -> Self {
        self.size = size;
        self.trigger_height = Some(size.height());
        self
    }

    /// Set an explicit trigger height in logical pixels.
    #[must_use]
    pub const fn with_trigger_height(mut self, height: u32) -> Self {
        self.trigger_height = Some(height);
        self
    }

    /// Set the trigger button width in logical pixels.
    #[must_use]
    pub const fn with_trigger_width(mut self, width: u32) -> Self {
        self.trigger_width = Some(width);
        self
    }

    /// Set the trigger width used when an adjacent clear button is shown.
    #[must_use]
    pub const fn with_clear_trigger_width(mut self, width: u32) -> Self {
        self.clear_trigger_width = Some(width);
        self
    }

    /// Set the width allocated to the text node inside the trigger content face.
    #[must_use]
    pub const fn with_label_width(mut self, width: u32) -> Self {
        self.label_width = Some(width);
        self
    }

    /// Set the popup container width in logical pixels.
    #[must_use]
    pub const fn with_menu_width(mut self, width: u32) -> Self {
        self.menu_width = Some(width);
        self
    }

    /// Set an explicit width in logical pixels on each rendered option row.
    #[must_use]
    pub const fn with_option_width(mut self, width: u32) -> Self {
        self.option_width = Some(width);
        self
    }

    /// Limit the scrollable results viewport to the given positive height in pixels.
    #[must_use]
    pub const fn with_results_panel(mut self, height: NonZeroU32) -> Self {
        self.results_height = Some(height);
        self
    }

    /// Prepend a static prefix before the selected option label on the trigger.
    #[must_use]
    pub fn with_title_prefix(mut self, prefix: impl Into<HtmlText>) -> Self {
        self.title_prefix = Some(prefix.into());
        self
    }

    /// Truncate trigger titles longer than `max_chars` with an ellipsis.
    #[must_use]
    pub const fn with_max_title_chars(mut self, max_chars: usize) -> Self {
        self.max_title_chars = Some(max_chars);
        self
    }

    /// Set the trailing icon asset path and accessible label shown inside the trigger.
    #[must_use]
    pub fn with_trigger_icon(
        mut self,
        asset: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
    ) -> Self {
        self.trigger_icon = Some(asset.into());
        self.trigger_icon_label = label.into();
        // Custom trigger icons match gpui-kit's xsmall (12px) icon sizing.
        self.trigger_icon_size = Some(12);
        self
    }

    /// Omit the custom icon face inside the trigger and render a plain `Button`.
    #[must_use]
    pub fn without_trigger_icon(mut self) -> Self {
        self.trigger_icon = None;
        self.trigger_icon_size = None;
        self
    }

    /// Render a plain `Button` trigger without its icon face when an option is selected.
    #[must_use]
    pub const fn with_plain_trigger_when_selected(mut self, plain: bool) -> Self {
        self.plain_trigger_when_selected = plain;
        self
    }

    /// Override the enabled and disabled utility classes on the trigger button.
    #[must_use]
    pub fn with_trigger_classes(
        mut self,
        enabled_class: impl Into<Cow<'static, str>>,
        disabled_class: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.trigger_class = enabled_class.into();
        self.disabled_trigger_class = disabled_class.into();
        self
    }

    /// Append utility classes to the trigger content face container.
    #[must_use]
    pub fn with_trigger_face_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.trigger_face_class = Some(class.into());
        self
    }

    /// Render a clear button next to the select when an option is selected.
    #[must_use]
    pub fn with_clear_button(mut self, clear_button: SelectClearButton) -> Self {
        self.clear_button = Some(clear_button);
        self
    }

    /// Render a `CancelButton` at the bottom of the open popup.
    #[must_use]
    pub fn with_dismiss_button(mut self, dismiss_button: SelectDismissButton) -> Self {
        self.dismiss_button = Some(dismiss_button);
        self
    }

    /// Attach signed view state to interactive buttons when true.
    #[must_use]
    pub const fn with_action_state(mut self, attach: bool) -> Self {
        self.attach_state = attach;
        self
    }

    /// Find the selected option matching `selected`, if present.
    #[must_use]
    pub fn find_option(&self, selected: Option<&str>) -> Option<&SelectOption> {
        let selected = selected?;
        self.all_options()
            .find(|option| option.value.as_ref().eq_ignore_ascii_case(selected))
    }

    fn full_title(&self, selected: Option<&str>) -> String {
        let Some(option) = self.find_option(selected) else {
            return self.placeholder.as_ref().to_owned();
        };
        match &self.title_prefix {
            Some(prefix) => format!("{}{}", prefix.as_ref(), option.display_title()),
            None => option.display_title().to_owned(),
        }
    }

    /// Compute the formatted trigger title for `selected`.
    #[must_use]
    pub fn formatted_title(&self, selected: Option<&str>) -> String {
        let title = self.full_title(selected);
        if let Some(max_chars) = self.max_title_chars {
            if title.chars().count() > max_chars {
                let keep = max_chars.saturating_sub(3);
                return format!("{}…", title.chars().take(keep).collect::<String>());
            }
        }
        title
    }

    /// Return true when an option matching `value` is visible under `query`.
    #[must_use]
    pub fn matches_query(&self, value: &str, query: &str) -> bool {
        let needle = query.to_lowercase();
        self.all_options().any(|option| {
            option.value.as_ref().eq_ignore_ascii_case(value)
                && option.label.as_ref().to_lowercase().contains(&needle)
        })
    }

    /// Render the select control using the given `SelectState` and availability.
    #[must_use]
    pub fn render(&self, state: &SelectState, enabled: bool) -> Html {
        self.render_controlled(state.selected(), state.is_open(), state.query(), enabled)
    }

    /// Render the select control from explicit controlled values.
    #[must_use]
    pub fn render_controlled(
        &self,
        selected: Option<&str>,
        open: bool,
        query: &str,
        enabled: bool,
    ) -> Html {
        let open = open && enabled;
        let selected_option = self.find_option(selected);
        let has_selection = selected_option.is_some();
        let mut props = vec![
            ("id".into(), self.name.clone().into()),
            ("a11y_label".into(), self.placeholder.clone()),
            (
                "expanded".into(),
                if open { "true" } else { "false" }.into(),
            ),
            (
                "enabled".into(),
                if enabled { "true" } else { "false" }.into(),
            ),
        ];
        if let Some(option) = selected_option {
            props.push(("value".into(), option.value.clone().into()));
        }
        if matches!(self.presentation, PickerPresentation::Native) {
            props.push(("class".into(), "native-picker native-dropdown".into()));
        }
        let mut control = Html::view_element("Select", props, false);
        control
            .children
            .push(self.render_trigger(selected, open, enabled, has_selection));
        if open {
            control.children.push(self.render_popup(selected, query));
        }
        if let Some(clear) = self.clear_button.as_ref().filter(|_| has_selection) {
            let clear_view = self.render_clear(clear, enabled);
            let mut row =
                Html::view_element("Stack", vec![("axis".into(), "horizontal".into())], false);
            row.children.extend([control, clear_view]);
            return row;
        }
        control
    }

    fn all_options(&self) -> impl Iterator<Item = &SelectOption> {
        self.options
            .iter()
            .chain(self.groups.iter().flat_map(|group| &group.options))
    }

    fn effective_height(&self) -> u32 {
        self.trigger_height.unwrap_or_else(|| self.size.height())
    }

    fn render_trigger(
        &self,
        selected: Option<&str>,
        open: bool,
        enabled: bool,
        has_selection: bool,
    ) -> Html {
        let show_icon =
            !(self.plain_trigger_when_selected && has_selection) && self.trigger_icon.is_some();
        let button_title = if show_icon {
            self.full_title(selected)
        } else {
            self.formatted_title(selected)
        };
        let base_class = if enabled {
            self.trigger_class.as_ref()
        } else {
            self.disabled_trigger_class.as_ref()
        };
        let mut class = format!("{base_class} {}", self.size.trigger_class());
        if open && enabled {
            class.push_str(" kit-combo-trigger-open");
        }
        let mut button = Button::new(
            format!("{}-trigger", self.name),
            button_title,
            self.actions.toggle.clone(),
        )
        .with_value(if open { "close" } else { "open" })
        .with_utility_classes(class);
        if self.attach_state {
            button = button.with_action_state();
        }
        let width = if has_selection && self.clear_button.is_some() {
            self.clear_trigger_width.or(self.trigger_width)
        } else {
            self.trigger_width
        };
        let height = self.effective_height().to_string();
        let apply_dimensions = |node: &mut Html| {
            if let Some(width) = width {
                node.attributes
                    .push(("width".into(), width.to_string().into()));
            }
            if self.trigger_height.is_some() || self.trigger_width.is_some() {
                node.attributes
                    .push(("height".into(), height.clone().into()));
            }
        };

        let face_title = self.formatted_title(selected);
        let mut label_attrs = vec![("class".into(), "select-trigger-label".into())];
        if let Some(label_width) = self.label_width {
            label_attrs.push(("width".into(), label_width.to_string().into()));
        }
        let mut label_node = Html::view_element("Text", label_attrs, false);
        label_node.children.push(Html {
            text: Some(face_title.into()),
            ..Html::new()
        });
        let face_class = match self
            .trigger_face_class
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            Some(extra) => format!("kit-combo-face {extra}"),
            None => String::from("kit-combo-face"),
        };
        let mut face = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("spacing".into(), "4".into()),
                ("class".into(), face_class.into()),
            ],
            false,
        );
        face.children.push(label_node);
        if show_icon {
            if self.label_width.is_none() {
                face.children.push(Html::view_element(
                    "Stack",
                    vec![("class".into(), "kit-combo-fill".into())],
                    false,
                ));
            }
            let icon_asset = self
                .trigger_icon
                .as_ref()
                .expect("Checked trigger icon presence");
            let icon = sized_icon(
                format!("{}-icon", self.name),
                "icon-tint input-gallery-description",
                icon_asset.clone(),
                self.trigger_icon_size
                    .unwrap_or_else(|| self.size.icon_size()),
            );
            face.children.push(icon);
        }

        let mut trigger_button = button
            .append_class("button-with-content-trigger")
            .render(enabled);
        apply_dimensions(&mut trigger_button);
        button_content_layout(trigger_button, face)
    }

    fn render_clear(&self, clear: &SelectClearButton, enabled: bool) -> Html {
        let mut command = Button::new(
            clear.id.clone(),
            clear.label.clone(),
            self.actions.clear_action().clone(),
        )
        .with_value(clear.id.clone())
        .with_utility_classes(clear.class.clone());
        if self.attach_state {
            command = command.with_action_state();
        }
        let icon = sized_icon(
            format!("{}-icon", clear.id),
            "icon-tint input-gallery-description",
            clear.icon.clone(),
            self.size.icon_size().min(14),
        );
        let mut button_node = command
            .append_class("button-with-content-trigger")
            .render(enabled);
        button_node
            .attributes
            .push(("height".into(), self.effective_height().to_string().into()));
        button_content_layout(button_node, icon)
    }

    fn render_popup(&self, selected: Option<&str>, query: &str) -> Html {
        let mut popup_items = Vec::new();
        if self.searchable {
            let mut search_field = TextInput::search(
                format!("{}-query", self.name),
                self.search_placeholder.clone(),
            )
            .with_placeholder(self.search_placeholder.clone())
            .with_utility_classes(
                "popup-initial-focus focus-on-update kit-combo-search select-search-input",
            )
            .with_change(self.actions.query.clone());
            if self.attach_state {
                search_field = search_field.with_action_state();
            }
            let search_field = search_field.render(query.to_owned());
            let mut search_bar = Html::view_element(
                "Stack",
                vec![
                    ("axis".into(), "horizontal".into()),
                    ("align".into(), "center".into()),
                    ("spacing".into(), "8".into()),
                    (
                        "class".into(),
                        "kit-combo-search-bar select-search-bar".into(),
                    ),
                ],
                false,
            );
            search_bar.children.extend([
                sized_icon(
                    format!("{}-search-icon", self.name),
                    "icon-tint kit-combo-icon",
                    self.search_icon.clone(),
                    14,
                ),
                search_field,
            ]);
            popup_items.push(search_bar);
        }

        let matches = self.render_matches(selected, query);
        if let Some(height) = self.results_height {
            let mut results = Html::view_element(
                "Scroll",
                vec![
                    ("id".into(), format!("{}-results", self.name).into()),
                    (
                        "class".into(),
                        "choice-fixed-results kit-combo-list select-popup-list".into(),
                    ),
                    ("height".into(), format!("{height}").into()),
                ],
                false,
            );
            results.children = matches;
            popup_items.push(results);
        } else {
            let mut list = Html::view_element(
                "Stack",
                vec![
                    ("class".into(), "kit-combo-list select-popup-list".into()),
                    ("spacing".into(), "2".into()),
                ],
                false,
            );
            list.children = matches;
            popup_items.push(list);
        }

        if let Some(dismiss) = &self.dismiss_button {
            let mut cancel = CancelButton::new(
                dismiss.id.clone(),
                dismiss.label.clone(),
                self.actions.dismiss_action().clone(),
            )
            .with_value(dismiss.value.clone())
            .with_utility_classes("skip-tab center-face popup-escape-dismiss");
            if self.attach_state {
                cancel = cancel.with_action_state();
            }
            // Keep the dismiss button hidden so outside clicks and Escape close the menu.
            let mut hidden_commands = Html::view_element(
                "Stack",
                vec![("class".into(), "kit-combo-commands".into())],
                false,
            );
            hidden_commands.children.push(cancel.render(true));
            popup_items.push(hidden_commands);
        }

        let mut stack_attrs = vec![("spacing".into(), "0".into())];
        if let Some(width) = self.menu_width.or(self.trigger_width) {
            stack_attrs.push(("width".into(), width.to_string().into()));
        }
        let mut content = Html::view_element("Stack", stack_attrs, false);
        content.children = popup_items;

        let mut popup = Popover::new(format!("{}-menu", self.name), self.popup_label.clone())
            .with_anchor(format!("{}-trigger", self.name))
            .with_utility_classes(
                "popup-p-0 popup-dropdown popup-gap-4 dismiss-on-trigger select-popup",
            );
        popup.open();
        popup.render(content).expect("The select menu is open")
    }

    fn render_matches(&self, selected: Option<&str>, query: &str) -> Vec<Html> {
        let needle = query.to_lowercase();
        let mut matches = self.matching_options(&self.options, &needle, selected);
        for group in &self.groups {
            let options = self.matching_options(&group.options, &needle, selected);
            if options.is_empty() {
                continue;
            }
            let group_id = format!("{}-{}", self.name, group.name);
            let mut heading = Html::view_element(
                "Text",
                vec![
                    ("id".into(), format!("{group_id}-heading").into()),
                    (
                        "class".into(),
                        "kit-combo-group select-group-heading".into(),
                    ),
                ],
                false,
            );
            heading.children.push(Html {
                text: Some(group.label.clone()),
                ..Html::new()
            });
            let mut section_attrs = vec![
                ("id".into(), group_id.into()),
                ("a11y_label".into(), group.label.clone()),
                ("spacing".into(), "2".into()),
            ];
            if let Some(width) = self.option_width {
                section_attrs.push(("width".into(), width.to_string().into()));
            }
            let mut section = Html::view_element("Stack", section_attrs, false);
            section.children.push(heading);
            section.children.extend(options);
            matches.push(section);
        }

        if matches.is_empty() {
            let mut empty_text = Html::view_element(
                "Text",
                vec![
                    ("id".into(), format!("{}-empty", self.name).into()),
                    ("class".into(), "kit-combo-muted select-empty-text".into()),
                ],
                false,
            );
            empty_text.children.push(Html {
                text: Some(self.empty_label.clone()),
                ..Html::new()
            });
            let mut empty_wrap = Html::view_element(
                "Stack",
                vec![
                    ("class".into(), "kit-combo-empty select-empty".into()),
                    ("align".into(), "center".into()),
                ],
                false,
            );
            empty_wrap.children.push(empty_text);
            matches.push(empty_wrap);
        }
        matches
    }

    fn matching_options(
        &self,
        options: &[SelectOption],
        query: &str,
        selected: Option<&str>,
    ) -> Vec<Html> {
        options
            .iter()
            .filter(|option| option.label.as_ref().to_lowercase().contains(query))
            .map(|option| {
                let name = format!("{}-{}", self.name, option.value);
                let is_selected =
                    selected.is_some_and(|value| option.value.as_ref().eq_ignore_ascii_case(value));
                let mut classes = format!(
                    "kit-alert-choice select-option {}",
                    self.size.option_class()
                );
                if matches!(self.row_sizing, SelectRowSizing::Variable) {
                    classes.push_str(" select-option-variable");
                }
                if is_selected {
                    classes.push_str(" select-option-selected");
                }
                if !option.enabled {
                    classes.push_str(" select-option-disabled");
                }
                let mut radio_builder = Radio::new(
                    name,
                    option.label.clone(),
                    option.value.clone(),
                    self.actions.select.clone(),
                )
                .with_utility_classes(classes)
                .with_property_updates();
                if let Some(description) = &option.description {
                    radio_builder = radio_builder.with_description(description.clone());
                }
                if self.attach_state {
                    radio_builder = radio_builder.with_action_state();
                }
                let mut radio = radio_builder.render(is_selected, option.enabled);
                if let Some(width) = self.option_width {
                    radio
                        .attributes
                        .push(("width".into(), width.to_string().into()));
                }
                radio
            })
            .collect()
    }
}
