//! Searchable single-select and multi-select combobox controls.

use alloc::{
    borrow::{Cow, ToOwned},
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use foundation_ui_traits::{Html, HtmlText};

use super::{
    DropdownMode, PickerPresentation, fill_spacer, horizontal_row, named_text, picker_button,
    sized_icon, with_class,
};
use crate::components::{CancelButton, TextInput, overlays::Popover};

/// Asset paths for combobox trigger, search, and row icons.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComboboxIcons {
    /// Leading search field icon asset path.
    pub search: Cow<'static, str>,
    /// Clear button icon asset path for search queries and removable chips.
    pub clear: Cow<'static, str>,
    /// Trailing trigger caret icon asset path.
    pub caret: Cow<'static, str>,
    /// Default selection mark icon asset path.
    pub check: Cow<'static, str>,
    /// Empty search result icon asset path.
    pub empty: Cow<'static, str>,
    /// Footer add action icon asset path.
    pub add: Cow<'static, str>,
}

impl ComboboxIcons {
    /// Build standard combobox icon paths under the given asset directory prefix.
    #[must_use]
    pub fn from_root(root: &str) -> Self {
        let root = root.trim_end_matches('/');
        Self {
            search: format!("{root}/search.svg").into(),
            clear: format!("{root}/close.svg").into(),
            caret: format!("{root}/chevron-down.svg").into(),
            check: format!("{root}/check.svg").into(),
            empty: format!("{root}/inbox.svg").into(),
            add: format!("{root}/plus.svg").into(),
        }
    }
}

impl Default for ComboboxIcons {
    fn default() -> Self {
        Self::from_root("/explorer-media")
    }
}

/// Named option group heading inside a combobox popup.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComboboxGroup {
    label: HtmlText,
}

impl ComboboxGroup {
    /// Create a combobox group with a visible heading label.
    #[must_use]
    pub fn new(label: impl Into<HtmlText>) -> Self {
        Self {
            label: label.into(),
        }
    }

    /// Return the group heading label.
    #[must_use]
    pub fn label(&self) -> &str {
        self.label.as_ref()
    }
}

/// One selectable item inside a combobox list.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComboboxOption {
    label: HtmlText,
    icon: Option<Cow<'static, str>>,
    group: Option<usize>,
    enabled: bool,
    pinned: bool,
    badge: Option<HtmlText>,
}

impl ComboboxOption {
    /// Create an enabled option with a visible label.
    #[must_use]
    pub fn new(label: impl Into<HtmlText>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            group: None,
            enabled: true,
            pinned: false,
            badge: None,
        }
    }

    /// Attach an icon asset path to this option.
    #[must_use]
    pub fn with_icon(mut self, asset: impl Into<Cow<'static, str>>) -> Self {
        self.icon = Some(asset.into());
        self
    }

    /// Assign this option to a group index in the combobox group list.
    #[must_use]
    pub const fn with_group(mut self, group: usize) -> Self {
        self.group = Some(group);
        self
    }

    /// Mark whether the option can be selected or deselected.
    #[must_use]
    pub const fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Keep this option selected and prevent user toggles.
    #[must_use]
    pub const fn with_pinned(mut self, pinned: bool) -> Self {
        self.pinned = pinned;
        self
    }

    /// Attach a trailing badge chip label to this option row.
    #[must_use]
    pub fn with_badge(mut self, badge: impl Into<HtmlText>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Return the visible option label.
    #[must_use]
    pub fn label(&self) -> &str {
        self.label.as_ref()
    }

    /// Return the optional option icon asset path.
    #[must_use]
    pub fn icon(&self) -> Option<&str> {
        self.icon.as_deref()
    }

    /// Return the optional group index.
    #[must_use]
    pub const fn group(&self) -> Option<usize> {
        self.group
    }

    /// Return true when the option is enabled.
    #[must_use]
    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Return true when the option is pinned.
    #[must_use]
    pub const fn is_pinned(&self) -> bool {
        self.pinned
    }

    /// Return the optional trailing badge text.
    #[must_use]
    pub fn badge(&self) -> Option<&str> {
        self.badge.as_deref()
    }
}

/// Selection policy for a combobox.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ComboboxSelectionMode {
    /// Choose one item and close the popup on selection.
    #[default]
    Single,
    /// Toggle multiple items with an optional maximum selection limit.
    Multiple {
        /// Maximum number of simultaneous selections.
        max_selections: Option<usize>,
    },
}

/// Presentation of selected items inside the combobox trigger button.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum ComboboxTriggerMode {
    /// Show comma-joined labels or the empty prompt.
    #[default]
    Labels,
    /// Show the first selected label with a remove button and overflow counter.
    Badges,
    /// Show up to `max_visible` chips and a `+N more` overflow chip.
    Overflow {
        /// Maximum number of individual chips shown before summarizing.
        max_visible: usize,
    },
    /// Show a circular count badge and noun label.
    Count {
        /// Noun shown beside the circular selection count.
        noun: HtmlText,
    },
}

/// Optional action button rendered below the option list.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComboboxFooterAction {
    suffix: Cow<'static, str>,
    label: HtmlText,
    icon: Option<Cow<'static, str>>,
}

impl ComboboxFooterAction {
    /// Create a footer action with an identifier suffix and visible label.
    #[must_use]
    pub fn new(suffix: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            suffix: suffix.into(),
            label: label.into(),
            icon: None,
        }
    }

    /// Attach a leading icon asset path to the footer action.
    #[must_use]
    pub fn with_icon(mut self, asset: impl Into<Cow<'static, str>>) -> Self {
        self.icon = Some(asset.into());
        self
    }
}

/// Controlled selection, popup, query, and cursor state for one combobox.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ComboboxState {
    selected: Vec<usize>,
    open: bool,
    focus_trigger: bool,
    query: String,
    cursor: usize,
}

impl ComboboxState {
    /// Create an empty closed combobox state.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            selected: Vec::new(),
            open: false,
            focus_trigger: false,
            query: String::new(),
            cursor: 0,
        }
    }

    /// Create a closed combobox state with initial selected option indices.
    #[must_use]
    pub fn with_selected(indices: impl IntoIterator<Item = usize>) -> Self {
        Self {
            selected: indices.into_iter().collect(),
            ..Self::default()
        }
    }

    /// Return true when the popup is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Return true when the trigger should request focus on update.
    #[must_use]
    pub const fn has_trigger_focus(&self) -> bool {
        self.focus_trigger
    }

    /// Return the selected option indices in selection order.
    #[must_use]
    pub fn selected(&self) -> &[usize] {
        &self.selected
    }

    /// Return the active search query text.
    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Return the highlighted filtered row index.
    #[must_use]
    pub const fn cursor(&self) -> usize {
        self.cursor
    }

    /// Open the popup, clear the query, and place the cursor on the first selection.
    pub fn open(&mut self) {
        self.open = true;
        self.focus_trigger = false;
        self.query.clear();
        self.cursor = self.selected.first().copied().unwrap_or(0);
    }

    /// Close the popup, restore trigger focus, clear the query, and reset the cursor.
    pub fn close(&mut self) {
        self.open = false;
        self.focus_trigger = true;
        self.query.clear();
        self.cursor = 0;
    }

    /// Clear or set whether the trigger requests focus on the next render.
    pub const fn set_focus_trigger(&mut self, focused: bool) {
        self.focus_trigger = focused;
    }

    /// Close the popup without requesting trigger focus.
    pub fn dismiss_silently(&mut self) {
        self.open = false;
        self.focus_trigger = false;
        self.query.clear();
        self.cursor = 0;
    }

    /// Update the filter query and reset the cursor to the first match.
    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = query.into();
        self.cursor = 0;
    }

    /// Clear the filter query and reset the cursor.
    pub fn clear_query(&mut self) {
        self.query.clear();
        self.cursor = 0;
    }

    /// Clear all selected indices and reset the cursor.
    pub fn clear_selection(&mut self) {
        self.selected.clear();
        self.cursor = 0;
    }

    /// Move the highlighted cursor up within `match_count` visible rows.
    pub fn move_up(&mut self, match_count: usize) {
        self.cursor = self
            .cursor
            .checked_sub(1)
            .unwrap_or_else(|| match_count.saturating_sub(1));
    }

    /// Move the highlighted cursor down within `match_count` visible rows.
    pub fn move_down(&mut self, match_count: usize) {
        self.cursor = (self.cursor + 1) % match_count.max(1);
    }
}

#[derive(Clone, Debug, Default)]
struct ComboboxPresentation {
    trigger_use_option_icon: bool,
    trigger_pill: bool,
    show_option_icons: bool,
}

/// Configurable searchable combobox with trigger modes, groups, pins, limits, and popups.
#[derive(Clone, Debug)]
pub struct Combobox {
    name: Cow<'static, str>,
    label: HtmlText,
    prompt: HtmlText,
    action: Cow<'static, str>,
    attach_state: bool,
    enabled: bool,
    options: Vec<ComboboxOption>,
    groups: Vec<ComboboxGroup>,
    selection_mode: ComboboxSelectionMode,
    trigger_mode: ComboboxTriggerMode,
    trigger_icon: Option<Cow<'static, str>>,
    presentation: ComboboxPresentation,
    filter_options: bool,
    check_icon: Option<Cow<'static, str>>,
    footer: Option<ComboboxFooterAction>,
    icons: ComboboxIcons,
    popup_width: Cow<'static, str>,
    search_label: HtmlText,
    search_placeholder: HtmlText,
    popup_label: HtmlText,
    remove_selection_label: HtmlText,
    clear_search_label: HtmlText,
    picker_presentation: PickerPresentation,
}

impl Combobox {
    /// Default popup width in pixels matching standard desktop dropdown panels.
    const DEFAULT_POPUP_WIDTH: &'static str = "280";

    /// Create a searchable combobox with a named root, accessibility label, prompt, action, and options.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        prompt: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
        options: Vec<ComboboxOption>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            prompt: prompt.into(),
            action: action.into(),
            attach_state: false,
            enabled: true,
            options,
            groups: Vec::new(),
            selection_mode: ComboboxSelectionMode::default(),
            trigger_mode: ComboboxTriggerMode::default(),
            trigger_icon: None,
            presentation: ComboboxPresentation::default(),
            filter_options: true,
            check_icon: None,
            footer: None,
            icons: ComboboxIcons::default(),
            popup_width: Cow::Borrowed(Self::DEFAULT_POPUP_WIDTH),
            search_label: HtmlText::from("Search choices"),
            search_placeholder: HtmlText::from("Search…"),
            popup_label: HtmlText::from("Choices"),
            remove_selection_label: HtmlText::from("Remove selection"),
            clear_search_label: HtmlText::from("Clear search"),
            picker_presentation: PickerPresentation::BuiltIn,
        }
    }

    /// Select built-in popup rendering or native operating system picker binding.
    #[must_use]
    pub const fn with_presentation(mut self, presentation: PickerPresentation) -> Self {
        self.picker_presentation = presentation;
        self
    }

    /// Alias for [`Self::with_presentation`] using [`DropdownMode`].
    #[must_use]
    pub const fn with_mode(self, mode: DropdownMode) -> Self {
        self.with_presentation(mode)
    }

    /// Return the configured combobox presentation mode.
    #[must_use]
    pub const fn presentation(&self) -> PickerPresentation {
        self.picker_presentation
    }

    /// Attach signed view state to interactive controls when true.
    #[must_use]
    pub const fn with_action_state(mut self, attach: bool) -> Self {
        self.attach_state = attach;
        self
    }

    /// Enable or disable opening and selecting from this combobox.
    #[must_use]
    pub const fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Set the named option groups used for section headings and group-name filtering.
    #[must_use]
    pub fn with_groups(mut self, groups: Vec<ComboboxGroup>) -> Self {
        self.groups = groups;
        self
    }

    /// Configure single or bounded multiple selection behavior.
    #[must_use]
    pub const fn with_selection_mode(mut self, mode: ComboboxSelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// Configure how the trigger displays active selections.
    #[must_use]
    pub fn with_trigger_mode(mut self, mode: ComboboxTriggerMode) -> Self {
        self.trigger_mode = mode;
        self
    }

    /// Show a fixed leading icon asset inside the trigger button.
    #[must_use]
    pub fn with_trigger_icon(mut self, asset: impl Into<Cow<'static, str>>) -> Self {
        self.trigger_icon = Some(asset.into());
        self
    }

    /// Display the first selected option icon inside the trigger button when non-empty.
    #[must_use]
    pub const fn with_selected_option_icon(mut self, enabled: bool) -> Self {
        self.presentation.trigger_use_option_icon = enabled;
        self
    }

    /// Style a non-empty default trigger label as a pill.
    #[must_use]
    pub const fn with_pill_trigger(mut self, enabled: bool) -> Self {
        self.presentation.trigger_pill = enabled;
        self
    }

    /// Show each option's leading icon inside popup rows.
    #[must_use]
    pub const fn with_option_icons(mut self, enabled: bool) -> Self {
        self.presentation.show_option_icons = enabled;
        self
    }

    /// Control whether typing in the search field hides non-matching options.
    #[must_use]
    pub const fn with_filter_options(mut self, enabled: bool) -> Self {
        self.filter_options = enabled;
        self
    }

    /// Override the check mark icon asset path used for selected option rows.
    #[must_use]
    pub fn with_check_icon(mut self, asset: impl Into<Cow<'static, str>>) -> Self {
        self.check_icon = Some(asset.into());
        self
    }

    /// Attach a custom action row at the bottom of the popup.
    #[must_use]
    pub fn with_footer(mut self, footer: ComboboxFooterAction) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Override the shared combobox icon asset paths.
    #[must_use]
    pub fn with_icons(mut self, icons: ComboboxIcons) -> Self {
        self.icons = icons;
        self
    }

    /// Set the popup stack width in pixels.
    #[must_use]
    pub fn with_popup_width(mut self, width: impl Into<Cow<'static, str>>) -> Self {
        self.popup_width = width.into();
        self
    }

    /// Return the visible labels for all currently selected option indices.
    #[must_use]
    pub fn selected_labels<'a>(&'a self, state: &ComboboxState) -> Vec<&'a str> {
        state
            .selected
            .iter()
            .filter_map(|&index| self.options.get(index).map(ComboboxOption::label))
            .collect()
    }

    /// Return matching option indices for `query` in display order.
    #[must_use]
    pub fn matching_indices(&self, query: &str) -> Vec<usize> {
        if !self.filter_options {
            return (0..self.options.len()).collect();
        }
        let query = query.to_lowercase();
        let matches_label =
            |option: &ComboboxOption| option.label().to_lowercase().contains(&query);
        if self.groups.is_empty() {
            return self
                .options
                .iter()
                .enumerate()
                .filter_map(|(i, option)| matches_label(option).then_some(i))
                .collect();
        }
        let mut rows = Vec::new();
        for (group_index, group) in self.groups.iter().enumerate() {
            let start = rows.len();
            rows.extend(self.options.iter().enumerate().filter_map(|(i, option)| {
                (option.group == Some(group_index) && matches_label(option)).then_some(i)
            }));
            if rows.len() == start && group.label().to_lowercase().contains(&query) {
                rows.extend(
                    self.options
                        .iter()
                        .enumerate()
                        .filter_map(|(i, option)| (option.group == Some(group_index)).then_some(i)),
                );
            }
        }
        rows.extend(self.options.iter().enumerate().filter_map(|(i, option)| {
            (option.group.is_none() && matches_label(option)).then_some(i)
        }));
        rows
    }

    /// Return true when an option at `index` cannot be toggled under the current state.
    #[must_use]
    pub fn is_option_disabled(&self, state: &ComboboxState, index: usize) -> bool {
        let Some(option) = self.options.get(index) else {
            return true;
        };
        if !option.enabled || option.pinned {
            return true;
        }
        matches!(
            self.selection_mode,
            ComboboxSelectionMode::Multiple {
                max_selections: Some(limit)
            } if state.selected.len() >= limit && !state.selected.contains(&index)
        )
    }

    /// Return true when the option at `index` should render a selection mark.
    #[must_use]
    pub fn is_option_checked(&self, state: &ComboboxState, index: usize) -> bool {
        state.selected.contains(&index)
            || self
                .options
                .get(index)
                .is_some_and(ComboboxOption::is_pinned)
    }

    /// Select or toggle the option at `index` when allowed. Return true if the state changed.
    pub fn choose(&self, state: &mut ComboboxState, index: usize) -> bool {
        if self.is_option_disabled(state, index) {
            return false;
        }
        match self.selection_mode {
            ComboboxSelectionMode::Multiple { .. } => {
                if state.selected.contains(&index) {
                    state.selected.retain(|&item| item != index);
                } else {
                    state.selected.push(index);
                }
            }
            ComboboxSelectionMode::Single => {
                state.selected = vec![index];
                state.close();
            }
        }
        true
    }

    /// Apply a named interaction suffix such as `"trigger"`, `"close"`, `"up"`, `"down"`, `"confirm"`, `"dismiss"`, `"query-clear"`, or `"row-N"`.
    pub fn apply(&self, state: &mut ComboboxState, action: &str) -> bool {
        if action == "trigger" {
            if state.open {
                state.close();
            } else {
                state.open();
            }
            return true;
        }
        if matches!(self.trigger_mode, ComboboxTriggerMode::Badges)
            && action == "close"
            && !state.selected.is_empty()
        {
            let first = state.selected[0];
            self.choose(state, first);
            return true;
        }
        if !state.open {
            return false;
        }
        let rows = self.matching_indices(&state.query);
        match action {
            "dismiss" => state.close(),
            "confirm" if rows.is_empty() => return true,
            "query-clear" => state.clear_query(),
            "up" => self.move_cursor(state, &rows, false),
            "down" => self.move_cursor(state, &rows, true),
            _ => {
                let index = if action == "confirm" {
                    Some(state.cursor)
                } else {
                    action.strip_prefix("row-").and_then(|n| n.parse().ok())
                };
                let Some(option_index) = index.and_then(|n| rows.get(n)).copied() else {
                    return false;
                };
                self.choose(state, option_index);
            }
        }
        true
    }

    fn move_cursor(&self, state: &mut ComboboxState, rows: &[usize], forward: bool) {
        let len = rows.len();
        if len == 0 {
            return;
        }
        let start = state.cursor.min(len - 1);
        for step in 1..=len {
            let candidate = if forward {
                (start + step) % len
            } else {
                (start + len - step) % len
            };
            if !self.is_option_disabled(state, rows[candidate]) {
                state.cursor = candidate;
                return;
            }
        }
    }

    /// Render the combobox root, trigger button, and open popup list.
    #[must_use]
    pub fn render(&self, state: &ComboboxState) -> Html {
        let open = state.open && self.enabled;
        let trigger = self.render_trigger(state);
        let popup = open.then(|| self.render_popup(state));
        let root_class = if matches!(self.picker_presentation, PickerPresentation::Native) {
            "kit-combo-control native-picker native-dropdown"
        } else {
            "kit-combo-control"
        };
        let attrs = vec![
            ("id".into(), self.name.clone().into()),
            ("a11y_label".into(), self.label.clone()),
            (
                "expanded".into(),
                if open { "true" } else { "false" }.into(),
            ),
            (
                "enabled".into(),
                if self.enabled { "true" } else { "false" }.into(),
            ),
            ("class".into(), root_class.into()),
        ];
        let mut control = Html::view_element("Combobox", attrs, false);
        control.children.push(trigger);
        if let Some(popup) = popup {
            control.children.push(popup);
        }
        control
    }

    fn render_trigger(&self, state: &ComboboxState) -> Html {
        let base = self.name.as_ref();
        let labels = self.selected_labels(state);
        let selected_text = if labels.is_empty() {
            self.prompt.as_ref().to_owned()
        } else {
            labels.join(", ")
        };
        let mut items = self.render_trigger_body(state, &labels, &selected_text);
        items.push(fill_spacer());
        if !matches!(
            self.trigger_mode,
            ComboboxTriggerMode::Count { .. } | ComboboxTriggerMode::Overflow { .. }
        ) {
            items.push(sized_icon(
                format!("{base}-caret"),
                "icon-tint kit-combo-icon",
                self.icons.caret.clone(),
                16,
            ));
        }
        let open = state.open && self.enabled;
        let trigger_class = match (open, state.focus_trigger) {
            (true, true) => "kit-combo-trigger kit-combo-trigger-open focus-on-update center-face",
            (true, false) => "kit-combo-trigger kit-combo-trigger-open center-face",
            (false, true) => "kit-combo-trigger focus-on-update center-face",
            (false, false) => "kit-combo-trigger center-face",
        };
        picker_button(
            format!("{base}-trigger"),
            selected_text,
            self.action.clone(),
            trigger_class,
            self.attach_state,
        )
        .render_with_content(horizontal_row(items, "kit-combo-face", "8"), self.enabled)
    }

    fn render_trigger_body(
        &self,
        state: &ComboboxState,
        labels: &[&str],
        selected_text: &str,
    ) -> Vec<Html> {
        let base = self.name.as_ref();
        let empty = labels.is_empty();
        match &self.trigger_mode {
            ComboboxTriggerMode::Count { noun } if !empty => {
                self.render_trigger_count(labels.len(), noun)
            }
            ComboboxTriggerMode::Overflow { max_visible } if !empty => {
                self.render_trigger_overflow(labels, *max_visible)
            }
            ComboboxTriggerMode::Badges if !empty => self.render_trigger_badges(labels),
            _ => {
                let mut items = Vec::new();
                if let Some(asset) = &self.trigger_icon {
                    items.push(sized_icon(
                        format!("{base}-icon"),
                        "icon-tint kit-combo-icon",
                        asset.clone(),
                        16,
                    ));
                }
                if self.presentation.trigger_use_option_icon && !empty {
                    if let Some(asset) = state
                        .selected
                        .first()
                        .and_then(|&index| self.options.get(index))
                        .and_then(|option| option.icon.as_ref())
                    {
                        items.push(sized_icon(
                            format!("{base}-icon"),
                            "icon-tint kit-combo-icon",
                            asset.clone(),
                            16,
                        ));
                    }
                }
                let class = if self.presentation.trigger_pill && !empty {
                    "kit-combo-pill"
                } else if empty {
                    "kit-combo-label kit-combo-muted"
                } else {
                    "kit-combo-label"
                };
                items.push(named_text(
                    format!("{base}-label"),
                    selected_text.to_owned(),
                    class,
                ));
                items
            }
        }
    }

    fn render_trigger_count(&self, count: usize, noun: &HtmlText) -> Vec<Html> {
        let base = self.name.as_ref();
        let count_text = if count > 99 {
            "99+".to_owned()
        } else {
            count.to_string()
        };
        let num = named_text(format!("{base}-number"), count_text, "kit-combo-number");
        let mut circle = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{base}-circle").into()),
                ("class".into(), "kit-combo-circle".into()),
                ("align".into(), "center".into()),
                ("spacing".into(), "0".into()),
            ],
            false,
        );
        circle.children.push(num);
        vec![
            circle,
            named_text(format!("{base}-label"), noun.clone(), "kit-combo-label"),
        ]
    }

    fn render_trigger_overflow(&self, labels: &[&str], max_visible: usize) -> Vec<Html> {
        let base = self.name.as_ref();
        let mut items = Vec::new();
        for (index, label) in labels.iter().take(max_visible).enumerate() {
            let chip_id = match index {
                0 => format!("{base}-first"),
                1 => format!("{base}-second"),
                other => format!("{base}-chip-{other}"),
            };
            items.push(named_text(chip_id, (*label).to_owned(), "kit-combo-chip"));
        }
        if labels.len() > max_visible {
            items.push(named_text(
                format!("{base}-more"),
                format!("+{} more", labels.len() - max_visible),
                "kit-combo-chip kit-combo-muted",
            ));
        }
        items
    }

    fn render_trigger_badges(&self, labels: &[&str]) -> Vec<Html> {
        let base = self.name.as_ref();
        let close_id = format!("{base}-close");
        let close_icon = sized_icon(
            format!("{close_id}-icon"),
            "icon-tint kit-combo-icon",
            self.icons.clear.clone(),
            12,
        );
        let chip = horizontal_row(
            vec![
                named_text(
                    format!("{base}-label"),
                    labels[0].to_owned(),
                    "kit-combo-label",
                ),
                picker_button(
                    close_id,
                    self.remove_selection_label.clone(),
                    self.action.clone(),
                    "kit-combo-small-action center-face",
                    self.attach_state,
                )
                .render_with_content(close_icon, self.enabled),
            ],
            "kit-combo-chip",
            "4",
        );
        let mut items = vec![chip];
        if labels.len() > 1 {
            items.push(named_text(
                format!("{base}-more"),
                format!("+{}", labels.len() - 1),
                "kit-combo-muted",
            ));
        }
        items
    }

    fn render_popup(&self, state: &ComboboxState) -> Html {
        let base = self.name.as_ref();
        let mut items = vec![self.render_search(state)];
        let mut list_items = Vec::new();
        let matches = self.matching_indices(&state.query);
        if matches.is_empty() {
            let empty_icon = sized_icon(
                format!("{base}-empty-icon"),
                "icon-tint kit-combo-icon",
                self.icons.empty.clone(),
                28,
            );
            let mut empty_stack = Html::view_element(
                "Stack",
                vec![
                    ("class".into(), "kit-combo-empty".into()),
                    ("align".into(), "center".into()),
                ],
                false,
            );
            empty_stack.children.push(empty_icon);
            list_items.push(empty_stack);
        }
        let check_asset = self.check_icon.as_ref().unwrap_or(&self.icons.check);
        let mut current_group = None;
        for (row_index, option_index) in matches.into_iter().enumerate() {
            let option = &self.options[option_index];
            if let Some(group_index) = option.group {
                if current_group != Some(group_index) {
                    current_group = Some(group_index);
                    if let Some(group) = self.groups.get(group_index) {
                        list_items.push(named_text(
                            format!("{base}-heading-{group_index}"),
                            group.label.clone(),
                            "kit-combo-group",
                        ));
                    }
                }
            }
            list_items.push(self.render_option_row(
                state,
                row_index,
                option_index,
                check_asset.as_ref(),
            ));
        }
        let mut list_stack = Html::view_element(
            "Stack",
            vec![
                ("class".into(), "kit-combo-list".into()),
                ("spacing".into(), "0".into()),
            ],
            false,
        );
        list_stack.children = list_items;
        items.push(list_stack);
        if let Some(footer) = &self.footer {
            let mut footer_wrap = Html::view_element(
                "Stack",
                vec![
                    ("class".into(), "kit-combo-footer".into()),
                    ("spacing".into(), "0".into()),
                ],
                false,
            );
            footer_wrap.children.push(self.render_footer_row(footer));
            items.push(footer_wrap);
        }
        items.push(self.render_bindings());

        let mut content = Html::view_element(
            "Stack",
            vec![
                ("width".into(), self.popup_width.clone().into()),
                ("spacing".into(), "0".into()),
            ],
            false,
        );
        content.children = items;
        let mut popup = Popover::new(format!("{base}-popup"), self.popup_label.clone())
            .with_anchor(format!("{base}-trigger"));
        popup.open();
        with_class(
            popup.render(content).expect("Open combobox popup"),
            "kit-combo-popup popup-p-0 popup-dropdown dismiss-on-trigger",
        )
    }

    fn render_option_row(
        &self,
        state: &ComboboxState,
        row_index: usize,
        option_index: usize,
        check_asset: &str,
    ) -> Html {
        let base = self.name.as_ref();
        let option = &self.options[option_index];
        let id = format!("{base}-row-{row_index}");
        let checked = self.is_option_checked(state, option_index);
        let enabled = !self.is_option_disabled(state, option_index);
        let mut parts = Vec::new();
        if self.presentation.show_option_icons {
            if let Some(asset) = &option.icon {
                parts.push(sized_icon(
                    format!("{id}-icon"),
                    "icon-tint kit-combo-icon",
                    asset.clone(),
                    16,
                ));
            }
        }
        let label_class = if enabled {
            "kit-combo-label"
        } else {
            "kit-combo-label kit-combo-muted"
        };
        parts.push(named_text(
            format!("{id}-label"),
            option.label.clone(),
            label_class,
        ));
        parts.push(fill_spacer());
        if checked {
            parts.push(sized_icon(
                format!("{id}-mark"),
                "icon-tint kit-combo-icon",
                check_asset.to_owned(),
                14,
            ));
        }
        if let Some(badge) = &option.badge {
            parts.push(named_text(
                format!("{id}-badge"),
                badge.clone(),
                "kit-combo-featured",
            ));
        }
        let row_class = match (enabled, row_index == state.cursor) {
            (true, true) => "kit-combo-row kit-combo-highlight selected-face center-face",
            (true, false) => "kit-combo-row selected-face center-face",
            (false, true) => {
                "kit-combo-row kit-combo-row-disabled kit-combo-highlight selected-face center-face"
            }
            (false, false) => "kit-combo-row kit-combo-row-disabled selected-face center-face",
        };
        picker_button(
            id,
            option.label.clone(),
            self.action.clone(),
            row_class,
            self.attach_state,
        )
        .with_selected(checked)
        .render_with_content(horizontal_row(parts, "kit-combo-face", "8"), enabled)
    }

    fn render_footer_row(&self, footer: &ComboboxFooterAction) -> Html {
        let base = self.name.as_ref();
        let suffix = footer.suffix.as_ref();
        let footer_icon = footer.icon.as_ref().unwrap_or(&self.icons.add).clone();
        let parts = vec![
            sized_icon(
                format!("{base}-{suffix}-icon"),
                "icon-tint kit-combo-icon",
                footer_icon,
                16,
            ),
            named_text(
                format!("{base}-{suffix}-label"),
                footer.label.clone(),
                "kit-combo-label",
            ),
            fill_spacer(),
        ];
        picker_button(
            format!("{base}-{suffix}"),
            footer.label.clone(),
            self.action.clone(),
            "kit-combo-row center-face",
            self.attach_state,
        )
        .render_with_content(horizontal_row(parts, "kit-combo-face", "8"), true)
    }

    fn render_bindings(&self) -> Html {
        let base = self.name.as_ref();
        let mut bindings: Vec<Html> = ["up", "down", "confirm"]
            .into_iter()
            .map(|action| {
                picker_button(
                    format!("{base}-{action}"),
                    action,
                    self.action.clone(),
                    "skip-tab center-face",
                    self.attach_state,
                )
                .render(true)
            })
            .collect();
        let dismiss_id = format!("{base}-dismiss");
        let mut dismiss = CancelButton::new(dismiss_id.clone(), "dismiss", self.action.clone())
            .with_value(dismiss_id)
            .with_utility_classes("skip-tab center-face popup-escape-dismiss");
        if self.attach_state {
            dismiss = dismiss.with_action_state();
        }
        bindings.push(dismiss.render(true));
        let mut commands = Html::view_element(
            "Stack",
            vec![("class".into(), "kit-combo-commands".into())],
            false,
        );
        commands.children = bindings;
        commands
    }

    fn render_search(&self, state: &ComboboxState) -> Html {
        let base = self.name.as_ref();
        let classes = format!(
            "popup-initial-focus focus-on-update input-up-{base}-up input-down-{base}-down editor-accept-{base}-confirm editor-dismiss-{base}-dismiss kit-combo-search"
        );
        let field = TextInput::search(format!("{base}-query"), self.search_label.clone())
            .with_placeholder(self.search_placeholder.clone())
            .with_utility_classes(classes)
            .with_change(self.action.clone())
            .render(state.query.clone());
        let mut items = vec![
            sized_icon(
                format!("{base}-magnifier"),
                "icon-tint kit-combo-icon",
                self.icons.search.clone(),
                16,
            ),
            field,
        ];
        if !state.query.is_empty() {
            let clear_id = format!("{base}-query-clear");
            let clear_icon = sized_icon(
                format!("{clear_id}-icon"),
                "icon-tint kit-combo-icon",
                self.icons.clear.clone(),
                14,
            );
            items.push(
                picker_button(
                    clear_id,
                    self.clear_search_label.clone(),
                    self.action.clone(),
                    "kit-combo-small-action center-face",
                    self.attach_state,
                )
                .render_with_content(clear_icon, true),
            );
        }
        horizontal_row(items, "kit-combo-search-bar", "8")
    }
}
