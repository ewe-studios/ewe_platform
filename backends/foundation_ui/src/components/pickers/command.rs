//! Searchable command palette, grouped rows, shortcuts, loading state, and dialog presentation.

use alloc::{
    borrow::{Cow, ToOwned},
    format,
    string::String,
    vec,
    vec::Vec,
};
use core::fmt::Write as _;

use foundation_ui_traits::{Html, HtmlText};

use super::{fill_spacer, horizontal_row, named_text, picker_button, sized_icon, with_class};
use crate::components::{
    navigation::{Separator, SeparatorAxis},
    Dialog, Kbd, TextInput,
};

/// Asset paths for command palette search, loading, check, and empty icons.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandIcons {
    /// Leading search bar icon asset path.
    pub search: Cow<'static, str>,
    /// Pending search spinner icon asset path.
    pub loading: Cow<'static, str>,
    /// Selected row check mark icon asset path.
    pub check: Cow<'static, str>,
    /// Empty results icon asset path.
    pub empty: Cow<'static, str>,
}

impl CommandIcons {
    /// Build standard command palette icon paths under the given asset directory prefix.
    #[must_use]
    pub fn from_root(root: &str) -> Self {
        let root = root.trim_end_matches('/');
        Self {
            search: format!("{root}/search.svg").into(),
            loading: format!("{root}/loader-circle.svg").into(),
            check: format!("{root}/check.svg").into(),
            empty: format!("{root}/search.svg").into(),
        }
    }
}

impl Default for CommandIcons {
    fn default() -> Self {
        Self::from_root("/explorer-media")
    }
}

/// Four-column quote payload rendered inside a command palette row.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandQuote {
    symbol: HtmlText,
    company: HtmlText,
    price: HtmlText,
    change: HtmlText,
}

impl CommandQuote {
    /// Create a quote row payload with symbol, company name, price, and delta string.
    #[must_use]
    pub fn new(
        symbol: impl Into<HtmlText>,
        company: impl Into<HtmlText>,
        price: impl Into<HtmlText>,
        change: impl Into<HtmlText>,
    ) -> Self {
        Self {
            symbol: symbol.into(),
            company: company.into(),
            price: price.into(),
            change: change.into(),
        }
    }

    /// Return the ticker symbol.
    #[must_use]
    pub fn symbol(&self) -> &str {
        self.symbol.as_ref()
    }

    /// Return the company name.
    #[must_use]
    pub fn company(&self) -> &str {
        self.company.as_ref()
    }

    /// Return the formatted quote price.
    #[must_use]
    pub fn price(&self) -> &str {
        self.price.as_ref()
    }

    /// Return the formatted quote change string.
    #[must_use]
    pub fn change(&self) -> &str {
        self.change.as_ref()
    }
}

/// Visual layout for one command palette row.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum CommandItemLayout {
    /// Leading icon, primary label, spacer, and trailing check or shortcut hint.
    #[default]
    Standard,
    /// Stacked label and optional secondary detail line without a leading icon.
    Detail {
        /// Optional supporting text rendered beneath the primary label.
        detail: Option<HtmlText>,
    },
    /// Two-column quote layout with symbol and company on the left and price and change on the right.
    Quote(CommandQuote),
}

/// Named group heading inside a command palette.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandGroup {
    label: HtmlText,
}

impl CommandGroup {
    /// Create a command group with a visible heading label.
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

/// One executable entry inside a command palette.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandItem {
    label: HtmlText,
    icon: Option<Cow<'static, str>>,
    shortcut: Option<Cow<'static, str>>,
    aliases: Vec<Cow<'static, str>>,
    group: Option<usize>,
    enabled: bool,
    checked: bool,
    layout: CommandItemLayout,
    row_class: Option<Cow<'static, str>>,
}

impl CommandItem {
    /// Create an enabled standard command item with a visible label.
    #[must_use]
    pub fn new(label: impl Into<HtmlText>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            shortcut: None,
            aliases: Vec::new(),
            group: None,
            enabled: true,
            checked: false,
            layout: CommandItemLayout::Standard,
            row_class: None,
        }
    }

    /// Attach a leading icon asset path to this command item.
    #[must_use]
    pub fn with_icon(mut self, asset: impl Into<Cow<'static, str>>) -> Self {
        self.icon = Some(asset.into());
        self
    }

    /// Bind a keyboard shortcut key (such as `"p"` or `"backspace"`) to this command item.
    #[must_use]
    pub fn with_shortcut(mut self, key: impl Into<Cow<'static, str>>) -> Self {
        self.shortcut = Some(key.into());
        self
    }

    /// Add search aliases matched alongside the primary label.
    #[must_use]
    pub fn with_aliases(
        mut self,
        aliases: impl IntoIterator<Item = impl Into<Cow<'static, str>>>,
    ) -> Self {
        self.aliases = aliases.into_iter().map(Into::into).collect();
        self
    }

    /// Assign this item to a group index in the palette group list.
    #[must_use]
    pub const fn with_group(mut self, group: usize) -> Self {
        self.group = Some(group);
        self
    }

    /// Mark whether the item can be navigated to or confirmed.
    #[must_use]
    pub const fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Show a trailing selection check mark on this item.
    #[must_use]
    pub const fn with_checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Render this item using the stacked label and optional detail layout.
    #[must_use]
    pub fn with_detail(mut self, detail: Option<HtmlText>) -> Self {
        self.layout = CommandItemLayout::Detail { detail };
        self
    }

    /// Render this item using the four-field quote layout.
    #[must_use]
    pub fn with_quote(mut self, quote: CommandQuote) -> Self {
        self.layout = CommandItemLayout::Quote(quote);
        self
    }

    /// Override the row density class (for example `"command-compact"` or `"command-expanded"`).
    #[must_use]
    pub fn with_row_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.row_class = Some(class.into());
        self
    }

    /// Return the visible item label.
    #[must_use]
    pub fn label(&self) -> &str {
        self.label.as_ref()
    }

    /// Return whether the item is enabled.
    #[must_use]
    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Return the optional group index.
    #[must_use]
    pub const fn group(&self) -> Option<usize> {
        self.group
    }

    /// Return the optional quote payload.
    #[must_use]
    pub const fn quote(&self) -> Option<&CommandQuote> {
        match &self.layout {
            CommandItemLayout::Quote(quote) => Some(quote),
            _ => None,
        }
    }
}

/// Scroll container configuration for long or asynchronous command result lists.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandScroll {
    id: Option<Cow<'static, str>>,
    class: Cow<'static, str>,
}

impl CommandScroll {
    /// Configure a scrollable result list with the given utility classes.
    #[must_use]
    pub fn new(class: impl Into<Cow<'static, str>>) -> Self {
        Self {
            id: None,
            class: class.into(),
        }
    }

    /// Override the scroll container identifier (defaults to `{palette_name}-results`).
    #[must_use]
    pub fn with_id(mut self, id: impl Into<Cow<'static, str>>) -> Self {
        self.id = Some(id.into());
        self
    }
}

/// Controlled query, cursor, and loading state for one command palette.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CommandState {
    query: String,
    cursor: usize,
    pending: bool,
}

impl CommandState {
    /// Create an idle command palette state with an empty query.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            query: String::new(),
            cursor: 0,
            pending: false,
        }
    }

    /// Return the active query text.
    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Return the currently highlighted source item index.
    #[must_use]
    pub const fn cursor(&self) -> usize {
        self.cursor
    }

    /// Return true while asynchronous search results are pending.
    #[must_use]
    pub const fn is_pending(&self) -> bool {
        self.pending
    }

    /// Update the pending state explicitly.
    pub const fn set_pending(&mut self, pending: bool) {
        self.pending = pending;
    }

    /// Reset query, cursor, and pending status back to defaults.
    pub fn reset(&mut self) {
        self.query.clear();
        self.cursor = 0;
        self.pending = false;
    }
}

/// Result of applying a command palette action.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CommandEventResult {
    /// The action was not recognized by this palette.
    Ignored,
    /// Palette state changed (query, cursor, or pending status).
    Updated,
    /// The palette requested dismissal.
    Dismissed,
    /// The enabled item at the given source index was confirmed.
    Confirmed(usize),
}

#[derive(Clone, Debug)]
struct CommandPresentation {
    show_empty_icon: bool,
    show_groups_when_querying: bool,
    show_hints: bool,
}

impl Default for CommandPresentation {
    fn default() -> Self {
        Self {
            show_empty_icon: false,
            show_groups_when_querying: true,
            show_hints: false,
        }
    }
}

#[derive(Clone, Debug)]
struct CommandBehavior {
    has_search: bool,
    async_search: bool,
    dismissible: bool,
}

impl Default for CommandBehavior {
    fn default() -> Self {
        Self {
            has_search: true,
            async_search: false,
            dismissible: false,
        }
    }
}

/// Reusable command palette supporting inline and dialog layouts, shortcuts, and async loading.
#[derive(Clone, Debug)]
pub struct CommandPalette {
    name: Cow<'static, str>,
    action: Cow<'static, str>,
    attach_state: bool,
    items: Vec<CommandItem>,
    groups: Vec<CommandGroup>,
    behavior: CommandBehavior,
    search_prompt: HtmlText,
    empty_label: HtmlText,
    presentation: CommandPresentation,
    empty_query_limit: Option<usize>,
    pending_delay_ms: u32,
    dialog_title: Option<HtmlText>,
    modal_title: Option<HtmlText>,
    scroll: Option<CommandScroll>,
    results_wrapper_id: Option<Cow<'static, str>>,
    results_wrapper_class: Option<Cow<'static, str>>,
    icons: CommandIcons,
}

impl CommandPalette {
    /// Default asynchronous resolution delay in milliseconds.
    const DEFAULT_PENDING_DELAY_MS: u32 = 400;

    /// Create a command palette with a base identifier, action name, and item list.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        action: impl Into<Cow<'static, str>>,
        items: Vec<CommandItem>,
    ) -> Self {
        Self {
            name: name.into(),
            action: action.into(),
            attach_state: false,
            items,
            groups: Vec::new(),
            behavior: CommandBehavior::default(),
            search_prompt: HtmlText::from("Type a command or search..."),
            empty_label: HtmlText::from("No results found."),
            presentation: CommandPresentation::default(),
            empty_query_limit: None,
            pending_delay_ms: Self::DEFAULT_PENDING_DELAY_MS,
            dialog_title: None,
            modal_title: None,
            scroll: None,
            results_wrapper_id: None,
            results_wrapper_class: None,
            icons: CommandIcons::default(),
        }
    }

    /// Attach signed view state to interactive controls when true.
    #[must_use]
    pub const fn with_action_state(mut self, attach: bool) -> Self {
        self.attach_state = attach;
        self
    }

    /// Set the named groups referenced by items.
    #[must_use]
    pub fn with_groups(mut self, groups: Vec<CommandGroup>) -> Self {
        self.groups = groups;
        self
    }

    /// Show or hide the search input field.
    #[must_use]
    pub const fn with_search(mut self, enabled: bool) -> Self {
        self.behavior.has_search = enabled;
        self
    }

    /// Set the search input accessibility label and placeholder text.
    #[must_use]
    pub fn with_search_prompt(mut self, prompt: impl Into<HtmlText>) -> Self {
        self.search_prompt = prompt.into();
        self
    }

    /// Set the text shown when no results match the active query.
    #[must_use]
    pub fn with_empty_label(mut self, label: impl Into<HtmlText>) -> Self {
        self.empty_label = label.into();
        self
    }

    /// Show an icon above the empty result message.
    #[must_use]
    pub const fn with_empty_icon(mut self, enabled: bool) -> Self {
        self.presentation.show_empty_icon = enabled;
        self
    }

    /// Control whether group headings remain visible while a non-empty query is active.
    #[must_use]
    pub const fn with_groups_when_querying(mut self, enabled: bool) -> Self {
        self.presentation.show_groups_when_querying = enabled;
        self
    }

    /// Limit how many items appear when the search query is empty.
    #[must_use]
    pub const fn with_empty_query_limit(mut self, limit: Option<usize>) -> Self {
        self.empty_query_limit = limit;
        self
    }

    /// Enter pending loading state when a non-empty query is typed.
    #[must_use]
    pub const fn with_async_search(mut self, enabled: bool) -> Self {
        self.behavior.async_search = enabled;
        self
    }

    /// Set the delay in milliseconds before the pending progress trigger resolves.
    #[must_use]
    pub const fn with_pending_delay_ms(mut self, delay_ms: u32) -> Self {
        self.pending_delay_ms = delay_ms;
        self
    }

    /// Configure the optional dialog caption header showing title and live match count.
    #[must_use]
    pub fn with_dialog_header(mut self, title: impl Into<HtmlText>) -> Self {
        self.dialog_title = Some(title.into());
        self
    }

    /// Configure the accessibility title of the modal wrapper when rendered as a dialog.
    #[must_use]
    pub fn with_modal_title(mut self, title: impl Into<HtmlText>) -> Self {
        self.modal_title = Some(title.into());
        self
    }

    /// Show or hide the keyboard navigation hint footer.
    #[must_use]
    pub const fn with_hints(mut self, enabled: bool) -> Self {
        self.presentation.show_hints = enabled;
        self
    }

    /// Enable escape dismissal bindings on the palette search field.
    #[must_use]
    pub const fn with_dismissible(mut self, dismissible: bool) -> Self {
        self.behavior.dismissible = dismissible;
        self
    }

    /// Wrap results inside a bounded scroll container.
    #[must_use]
    pub fn with_scroll(mut self, scroll: CommandScroll) -> Self {
        self.scroll = Some(scroll);
        self
    }

    /// Override the inner wrapper stack identifier and class around the palette sections.
    #[must_use]
    pub fn with_results_wrapper(
        mut self,
        id: impl Into<Cow<'static, str>>,
        class: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.results_wrapper_id = Some(id.into());
        self.results_wrapper_class = Some(class.into());
        self
    }

    /// Override the shared command palette icon asset paths.
    #[must_use]
    pub fn with_icons(mut self, icons: CommandIcons) -> Self {
        self.icons = icons;
        self
    }

    /// Return the source item indices matching `state` in source order.
    #[must_use]
    pub fn matching_indices(&self, state: &CommandState) -> Vec<usize> {
        if state.pending {
            return Vec::new();
        }
        let query = state.query.trim().to_lowercase();
        if query.is_empty() {
            let count = self
                .empty_query_limit
                .map_or(self.items.len(), |limit| self.items.len().min(limit));
            return (0..count).collect();
        }
        self.items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| {
                let matched = match &item.layout {
                    CommandItemLayout::Quote(quote) => {
                        quote.symbol().to_lowercase().contains(&query)
                            || quote.company().to_lowercase().contains(&query)
                    }
                    _ => {
                        item.label.as_ref().to_lowercase().contains(&query)
                            || item
                                .aliases
                                .iter()
                                .any(|alias| alias.to_lowercase().contains(&query))
                    }
                };
                matched.then_some(index)
            })
            .collect()
    }

    /// Place the cursor on the first enabled matching item, or zero if none exist.
    pub fn reset_cursor(&self, state: &mut CommandState) {
        state.cursor = self
            .matching_indices(state)
            .into_iter()
            .find(|&index| self.items.get(index).is_some_and(CommandItem::is_enabled))
            .unwrap_or_default();
    }

    /// Move the cursor to the next or previous enabled matching item.
    pub fn navigate(&self, state: &mut CommandState, forward: bool) {
        let mut rows = self.matching_indices(state);
        rows.retain(|&index| self.items.get(index).is_some_and(CommandItem::is_enabled));
        if !forward {
            rows.reverse();
        }
        if let Some(position) = rows.iter().position(|&index| index == state.cursor) {
            state.cursor = rows[(position + 1) % rows.len()];
        }
    }

    /// Apply a command palette action such as `"query"`, `"resolve"`, `"dismiss"`, `"up"`, `"down"`, `"confirm"`, or `"row-N"`.
    pub fn apply(&self, state: &mut CommandState, action: &str, query: &str) -> CommandEventResult {
        match action {
            "query" => {
                state.query = String::from(query);
                state.pending = self.behavior.async_search && !query.trim().is_empty();
                self.reset_cursor(state);
                CommandEventResult::Updated
            }
            "resolve" if state.pending => {
                state.pending = false;
                self.reset_cursor(state);
                CommandEventResult::Updated
            }
            "dismiss" => CommandEventResult::Dismissed,
            "up" | "down" => {
                self.navigate(state, action == "down");
                CommandEventResult::Updated
            }
            _ => {
                let index = if action == "confirm" {
                    state.cursor
                } else if let Some(parsed) = action
                    .strip_prefix("row-")
                    .and_then(|value| value.parse::<usize>().ok())
                {
                    parsed
                } else {
                    return CommandEventResult::Ignored;
                };
                if !self.items.get(index).is_some_and(CommandItem::is_enabled)
                    || !self.matching_indices(state).contains(&index)
                {
                    return CommandEventResult::Updated;
                }
                state.cursor = index;
                CommandEventResult::Confirmed(index)
            }
        }
    }

    /// Render the trigger button for a dialog-hosted command palette.
    #[must_use]
    pub fn render_trigger(
        &self,
        label: impl Into<HtmlText>,
        extra_classes: &str,
        focus: bool,
    ) -> Html {
        let base = self.name.as_ref();
        let focus_class = if focus { " focus-on-update" } else { "" };
        let classes = if extra_classes.is_empty() {
            format!("center-face command-trigger{focus_class}")
        } else {
            format!("center-face command-trigger {extra_classes}{focus_class}")
        };
        picker_button(
            format!("{base}-trigger"),
            label,
            self.action.clone(),
            classes,
            self.attach_state,
        )
        .render(true)
    }

    /// Render the palette wrapped inside a named modal dialog.
    #[must_use]
    pub fn render_modal(&self, state: &CommandState, active: bool) -> Html {
        let base = self.name.as_ref();
        let title = self
            .modal_title
            .clone()
            .or_else(|| self.dialog_title.clone())
            .unwrap_or_else(|| HtmlText::from("Commands"));
        let classes = if self.behavior.dismissible {
            "kit-confirm-modal kit-confirm-flush command-dialog sheet-overlay-closable"
        } else {
            "kit-confirm-modal kit-confirm-flush command-dialog"
        };
        with_class(
            Dialog::new(format!("{base}-modal"), title)
                .render(self.render_palette(state, true, active)),
            classes,
        )
    }

    /// Render the command palette body, search bar, result rows, and keyboard bindings.
    #[must_use]
    pub fn render_palette(&self, state: &CommandState, in_dialog: bool, active: bool) -> Html {
        let base = self.name.as_ref();
        let matches = self.matching_indices(state);
        let keys = self.key_classes(state, &matches);
        let mut items = Vec::new();
        if let Some(title) = &self.dialog_title {
            let count_label = if matches.len() == 1 {
                String::from("1 match")
            } else {
                format!("{} matches", matches.len())
            };
            let count = named_text(format!("{base}-count"), count_label, "kit-combo-label");
            let title_node = named_text(format!("{base}-title"), title.clone(), "kit-combo-label");
            items.push(horizontal_row(
                vec![title_node, fill_spacer(), count],
                "command-caption",
                "0",
            ));
            items.push(
                Separator::new(
                    format!("{base}-header-rule"),
                    SeparatorAxis::Horizontal,
                    false,
                )
                .with_utility_classes("command-rule")
                .render(None),
            );
        }
        if self.behavior.has_search {
            items.push(self.render_search(state, in_dialog, active, &keys));
        }
        items.push(self.render_results(state, &matches, active, &keys));
        if self.presentation.show_hints {
            let (up, down, enter, escape) = if cfg!(target_os = "macos") {
                ("↑", "↓", "⏎", "⎋")
            } else {
                ("Up", "Down", "Enter", "Esc")
            };
            let mut hints = Html::view_element(
                "Stack",
                vec![
                    ("id".into(), format!("{base}-hints").into()),
                    ("axis".into(), "horizontal".into()),
                    ("spacing".into(), "12".into()),
                    ("align".into(), "center".into()),
                    ("class".into(), "command-caption command-footer".into()),
                ],
                false,
            );
            hints.children.extend([
                footer_hint(base, "navigate", &[("up", up), ("down", down)], "Navigate"),
                footer_hint(base, "select", &[("enter", enter)], "Select"),
                footer_hint(base, "close", &[("escape", escape)], "Close"),
            ]);
            items.push(
                Separator::new(
                    format!("{base}-footer-rule"),
                    SeparatorAxis::Horizontal,
                    false,
                )
                .with_utility_classes("command-rule")
                .render(None),
            );
            items.push(hints);
        }
        items.push(self.render_bindings(state.pending));

        let mut wrapper_attrs = vec![("spacing".into(), "0".into())];
        if let Some(id) = &self.results_wrapper_id {
            wrapper_attrs.push(("id".into(), id.clone().into()));
        }
        let wrapper_class = self
            .results_wrapper_class
            .as_deref()
            .unwrap_or("kit-combo-section");
        wrapper_attrs.push(("class".into(), wrapper_class.to_owned().into()));
        let mut wrapper = Html::view_element("Stack", wrapper_attrs, false);
        wrapper.children = items;

        let palette_class = if in_dialog {
            "kit-combo-section command-dialog-body"
        } else {
            "command-palette"
        };
        let mut palette = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{base}-palette").into()),
                ("class".into(), palette_class.into()),
                ("spacing".into(), "0".into()),
            ],
            false,
        );
        palette.children.push(wrapper);
        palette
    }

    fn key_classes(&self, state: &CommandState, matches: &[usize]) -> String {
        let base = self.name.as_ref();
        let mut classes = format!("input-up-{base}-up input-down-{base}-down");
        if self.behavior.dismissible {
            let _ = write!(classes, " editor-dismiss-{base}-dismiss");
        }
        for (index, item) in self.items.iter().enumerate() {
            let Some(shortcut) = item.shortcut.as_deref() else {
                continue;
            };
            if shortcut.is_empty() || !matches.contains(&index) {
                continue;
            }
            if shortcut == "backspace" {
                if state.query.is_empty() {
                    let _ = write!(classes, " shortcut-backspace-{base}-row-{index}");
                }
            } else {
                let _ = write!(classes, " shortcut-mod-{shortcut}-{base}-row-{index}");
            }
        }
        classes
    }

    fn render_search(
        &self,
        state: &CommandState,
        in_dialog: bool,
        active: bool,
        keys: &str,
    ) -> Html {
        let base = self.name.as_ref();
        let focus = if active { "focus-on-update" } else { "" };
        let class = format!(
            "kit-combo-search command-query selectable-input {focus} editor-accept-{base}-confirm {keys}"
        );
        let mut field = TextInput::search(format!("{base}-query"), self.search_prompt.clone())
            .with_placeholder(self.search_prompt.clone())
            .with_utility_classes(class)
            .with_change(self.action.clone());
        if self.attach_state {
            field = field.with_action_state();
        }
        let field = field.render(state.query.clone());
        let search_icon = if state.pending {
            with_class(
                sized_icon(
                    format!("{base}-loading"),
                    "icon-tint command-icon",
                    self.icons.loading.clone(),
                    16,
                ),
                "spinner-ring",
            )
        } else {
            sized_icon(
                format!("{base}-search"),
                "icon-tint command-icon",
                self.icons.search.clone(),
                16,
            )
        };
        let spacing = if in_dialog { "8" } else { "6" };
        let row = horizontal_row(vec![search_icon, field], "command-field", spacing);
        let rule = Separator::new(
            format!("{base}-search-rule"),
            SeparatorAxis::Horizontal,
            false,
        )
        .with_utility_classes("command-rule")
        .render(None);
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("spacing".into(), "0".into()),
                ("class".into(), "kit-combo-section".into()),
            ],
            false,
        );
        container.children.extend([row, rule]);
        container
    }

    fn render_results(
        &self,
        state: &CommandState,
        matches: &[usize],
        active: bool,
        keys: &str,
    ) -> Html {
        let base = self.name.as_ref();
        let mut rendered = Vec::new();
        let mut previous_group = None;
        for &index in matches {
            let item = &self.items[index];
            if let Some(group_index) = item.group {
                if let Some(group) = self.groups.get(group_index) {
                    let title = group.label();
                    if previous_group != Some(group_index)
                        && !title.is_empty()
                        && (self.presentation.show_groups_when_querying
                            || state.query.trim().is_empty())
                    {
                        if previous_group.is_some() {
                            rendered.push(
                                Separator::new(
                                    format!("{base}-group-sep-{group_index}"),
                                    SeparatorAxis::Horizontal,
                                    false,
                                )
                                .with_utility_classes("command-rule command-separator")
                                .render(None),
                            );
                        }
                        rendered.push(named_text(
                            format!("{base}-group-{group_index}"),
                            group.label.clone(),
                            "command-muted command-group",
                        ));
                        previous_group = Some(group_index);
                    }
                }
            }
            rendered.push(self.render_row(state, index, active, keys));
        }

        if rendered.is_empty() && !state.pending {
            if self.presentation.show_empty_icon {
                rendered.push(sized_icon(
                    format!("{base}-empty-icon"),
                    "icon-tint command-icon",
                    self.icons.empty.clone(),
                    32,
                ));
            }
            rendered.push(named_text(
                format!("{base}-empty"),
                self.empty_label.clone(),
                "command-muted",
            ));
            let mut empty = Html::view_element(
                "Stack",
                vec![
                    ("align".into(), "center".into()),
                    ("spacing".into(), "8".into()),
                    ("class".into(), "kit-combo-empty".into()),
                ],
                false,
            );
            empty.children = rendered;
            return empty;
        }

        if let Some(scroll) = &self.scroll {
            let id = scroll
                .id
                .as_deref()
                .map_or_else(|| format!("{base}-results"), ToOwned::to_owned);
            let mut list = Html::view_element(
                "Scroll",
                vec![
                    ("id".into(), id.into()),
                    ("class".into(), scroll.class.clone().into()),
                    ("spacing".into(), "0".into()),
                ],
                false,
            );
            list.children = rendered;
            return list;
        }

        let mut list = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{base}-results").into()),
                ("class".into(), "command-list".into()),
                ("spacing".into(), "0".into()),
            ],
            false,
        );
        list.children = rendered;
        list
    }

    fn render_row(&self, state: &CommandState, index: usize, active: bool, keys: &str) -> Html {
        let base = self.name.as_ref();
        let id = format!("{base}-row-{index}");
        let item = &self.items[index];
        let enabled = item.enabled;
        let chosen = enabled && index == state.cursor;
        let selected = if chosen { "kit-combo-highlight" } else { "" };
        let focus = if chosen && active && !self.behavior.has_search {
            "focus-on-update"
        } else {
            ""
        };
        let (content, default_size_class) = match &item.layout {
            CommandItemLayout::Quote(quote) => (render_quote_row(&id, quote), "command-quote"),
            CommandItemLayout::Detail { detail } => (
                render_detail_row(&id, item.label.clone(), detail.as_ref()),
                "command-standard",
            ),
            CommandItemLayout::Standard => (
                self.render_standard_row(&id, item, chosen),
                "command-standard",
            ),
        };
        let size_class = item.row_class.as_deref().unwrap_or(default_size_class);
        let class =
            format!("command-row center-face selected-face {size_class} {selected} {focus} {keys}");
        picker_button(
            id,
            item.label.clone(),
            self.action.clone(),
            class,
            self.attach_state,
        )
        .with_selected(chosen)
        .render_with_content(content, enabled)
    }

    fn render_standard_row(&self, id: &str, item: &CommandItem, chosen: bool) -> Html {
        let label_class = if item.enabled {
            "kit-combo-label"
        } else {
            "kit-combo-label kit-combo-muted"
        };
        let label = named_text(format!("{id}-label"), item.label.clone(), label_class);
        let mut parts = Vec::new();
        if let Some(asset) = &item.icon {
            let icon_class = if chosen {
                "icon-tint command-icon-active"
            } else {
                "icon-tint command-icon"
            };
            parts.push(sized_icon(
                format!("{id}-icon"),
                icon_class,
                asset.clone(),
                16,
            ));
        }
        parts.push(label);
        parts.push(fill_spacer());
        if item.checked {
            parts.push(sized_icon(
                format!("{id}-check"),
                "icon-tint command-icon-active",
                self.icons.check.clone(),
                14,
            ));
        } else if let Some(shortcut) = item.shortcut.as_deref().filter(|key| !key.is_empty()) {
            let hint = match (cfg!(target_os = "macos"), shortcut) {
                (true, "backspace") => "⌫".to_owned(),
                (false, "backspace") => "Backspace".to_owned(),
                (true, key) => format!("⌘{}", key.to_uppercase()),
                (false, key) => format!("Ctrl+{}", key.to_uppercase()),
            };
            parts.push(
                Kbd::new(format!("{id}-hint"), hint)
                    .plain()
                    .with_utility_classes("command-key")
                    .render(),
            );
        }
        horizontal_row(parts, "kit-combo-face", "8")
    }

    fn render_bindings(&self, pending: bool) -> Html {
        let base = self.name.as_ref();
        let mut controls: Vec<Html> = ["up", "down", "confirm", "dismiss"]
            .into_iter()
            .map(|action| {
                let button = if action == "dismiss" && self.behavior.dismissible {
                    picker_button(
                        format!("{base}-{action}"),
                        action,
                        self.action.clone(),
                        "skip-tab modal-escape-only",
                        self.attach_state,
                    )
                    .as_cancel()
                } else {
                    picker_button(
                        format!("{base}-{action}"),
                        action,
                        self.action.clone(),
                        "skip-tab",
                        self.attach_state,
                    )
                };
                button.render(true)
            })
            .collect();
        if pending {
            let resolve = picker_button(
                format!("{base}-resolve"),
                "Finish search",
                self.action.clone(),
                "progress-step skip-tab",
                self.attach_state,
            )
            .render(true);
            let mut delay = Html::view_element(
                "Stack",
                vec![
                    ("id".into(), format!("{base}-delay").into()),
                    (
                        "class".into(),
                        format!("progress-interval-ms-{}", self.pending_delay_ms).into(),
                    ),
                ],
                false,
            );
            delay.children.push(resolve);
            controls.push(delay);
        }
        let mut stack = Html::view_element(
            "Stack",
            vec![("class".into(), "kit-combo-commands".into())],
            false,
        );
        stack.children = controls;
        stack
    }
}

fn footer_hint(base: &str, name: &str, keys: &[(&str, &str)], label: &str) -> Html {
    let mut children: Vec<Html> = keys
        .iter()
        .map(|(suffix, text)| {
            Kbd::new(format!("{base}-hint-{suffix}"), (*text).to_owned())
                .plain()
                .with_utility_classes("command-key")
                .render()
        })
        .collect();
    children.push(named_text(
        format!("{base}-hint-{name}"),
        label.to_owned(),
        "command-muted",
    ));
    horizontal_row(children, "command-hint-group", "4")
}

fn render_detail_row(id: &str, label: HtmlText, detail: Option<&HtmlText>) -> Html {
    let mut stack = Html::view_element(
        "Stack",
        vec![
            ("class".into(), "kit-combo-section".into()),
            ("spacing".into(), "4".into()),
        ],
        false,
    );
    stack
        .children
        .push(named_text(format!("{id}-label"), label, "kit-combo-label"));
    if let Some(detail) = detail {
        stack.children.push(named_text(
            format!("{id}-detail"),
            detail.clone(),
            "command-muted",
        ));
    }
    stack
}

fn render_quote_row(id: &str, quote: &CommandQuote) -> Html {
    let code = named_text(
        format!("{id}-symbol"),
        quote.symbol.clone(),
        "kit-combo-label",
    );
    let company = named_text(
        format!("{id}-company"),
        quote.company.clone(),
        "command-muted",
    );
    let price = named_text(
        format!("{id}-price"),
        quote.price.clone(),
        "kit-combo-label",
    );
    let tone = if quote.change().starts_with('-') {
        "command-loss"
    } else {
        "command-gain"
    };
    let delta = named_text(format!("{id}-change"), quote.change.clone(), tone);

    let mut left = Html::view_element(
        "Stack",
        vec![
            ("class".into(), "kit-combo-fill".into()),
            ("spacing".into(), "2".into()),
        ],
        false,
    );
    left.children.extend([code, company]);

    let mut right = Html::view_element(
        "Stack",
        vec![
            ("align".into(), "end".into()),
            ("spacing".into(), "2".into()),
        ],
        false,
    );
    right.children.extend([price, delta]);

    horizontal_row(vec![left, right], "kit-combo-face", "12")
}
