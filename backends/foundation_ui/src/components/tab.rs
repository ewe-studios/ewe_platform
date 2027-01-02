use alloc::{
    borrow::Cow,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use foundation_ui_traits::{Html, HtmlText};

use super::button::button_content_layout;
use crate::shared::tabs::{TabSize, TabStyle, EDITABLE_TAB_CLASS};

/// A named choice in a tab strip or its overflow menu.
#[derive(Clone, Debug)]
pub struct Tab {
    name: Cow<'static, str>,
    title: HtmlText,
    action: Cow<'static, str>,
    attach_state: bool,
    style: Option<TabStyle>,
    size: TabSize,
    max_width: Option<u16>,
    fill: bool,
    editable: bool,
    utility_classes: Cow<'static, str>,
    content: Option<Html>,
}

impl Tab {
    /// Define the control name, its displayed title and its named action.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        title: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            title: title.into(),
            action: action.into(),
            attach_state: false,
            style: None,
            size: TabSize::default(),
            max_width: None,
            fill: false,
            editable: false,
            utility_classes: Cow::Borrowed(""),
            content: None,
        }
    }

    /// Select the visual treatment of this choice.
    #[must_use]
    pub fn with_style(mut self, style: TabStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Set the height of this choice.
    #[must_use]
    pub fn with_size(mut self, size: TabSize) -> Self {
        self.size = size;
        self
    }

    /// Limit the label width in pixels. Keep the full accessible name.
    #[must_use]
    pub fn with_max_width(mut self, width: u16) -> Self {
        self.max_width = Some(width);
        self
    }

    /// Share the available width equally with other filling choices.
    #[must_use]
    pub fn with_equal_width(mut self) -> Self {
        self.fill = true;
        self
    }

    /// Use an icon or custom face. Keep the title as the accessible name.
    #[must_use]
    pub fn with_content(mut self, content: Html) -> Self {
        self.content = Some(content);
        self
    }

    /// Build a horizontal tab face with an optional leading icon, the title, and a named close marker.
    #[must_use]
    pub fn with_closable_content(
        self,
        close_id: impl Into<Cow<'static, str>>,
        leading_icon: Option<Html>,
    ) -> Self {
        let mut label = Html::view_element("Text", vec![], false);
        let mut label_text = Html::new();
        label_text.text = Some(self.title.clone());
        label.children.push(label_text);

        let mut close =
            Html::view_element("Text", vec![("id".into(), close_id.into().into())], false);
        let mut close_text = Html::new();
        close_text.text = Some("×".into());
        close.children.push(close_text);

        let mut face = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), "4".into()),
            ],
            false,
        );
        if let Some(icon) = leading_icon {
            face.children.push(icon);
        }
        face.children.extend([label, close]);
        self.with_content(face)
    }

    /// Send `context:<value>` on secondary click or Shift+F10.
    /// A sibling drop sends `before:<source-value>` or `after:<source-value>` to the target.
    /// Alt and an arrow key send `previous:<value>` or `next:<value>` to the focused tab.
    #[must_use]
    pub fn with_editing(mut self) -> Self {
        self.editable = true;
        self
    }

    /// Attach signed view state to the activation action.
    #[must_use]
    pub fn with_action_state(mut self) -> Self {
        self.attach_state = true;
        self
    }

    /// Append caller-owned utility classes to the rendered tab button.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = classes.into();
        self
    }

    /// Render the choice and send its stable application value on activation.
    #[must_use]
    pub fn render(&self, value: impl Into<HtmlText>, selected: bool) -> Html {
        self.render_enabled(value, selected, true)
    }

    /// Render a tab and omit activation when it is disabled.
    #[must_use]
    pub fn render_enabled(
        &self,
        value: impl Into<HtmlText>,
        selected: bool,
        enabled: bool,
    ) -> Html {
        let selected = if selected { "true" } else { "false" };
        let mut attributes = vec![
            ("id".into(), self.name.clone().into()),
            ("a11y_label".into(), self.title.clone()),
            ("checked".into(), selected.into()),
            ("value".into(), value.into()),
        ];
        let mut classes = Vec::new();
        if let Some(style) = self.style {
            classes.push(style.class());
        }
        match self.size {
            TabSize::XSmall => classes.push("tab-xsmall"),
            TabSize::Small => classes.push("tab-small"),
            TabSize::Medium => {}
            TabSize::Large => classes.push("tab-large"),
        }
        if self.fill {
            classes.push("tab-fill");
        }
        if self.editable {
            classes.push(EDITABLE_TAB_CLASS);
        }
        if self.content.is_some() {
            classes.push("button-with-content-trigger");
        }
        let width;
        if let Some(limit) = self.max_width {
            width = alloc::format!("tab-limit-{limit}");
            classes.push(&width);
        }
        if !self.utility_classes.is_empty() {
            classes.push(self.utility_classes.as_ref());
        }
        if !classes.is_empty() {
            attributes.push(("class".into(), classes.join(" ").into()));
        }
        if enabled {
            attributes.push(("ewe:on:tap".into(), self.action.clone().into()));
        } else {
            attributes.push(("enabled".into(), "false".into()));
        }
        let mut item = Html::view_element("Button", attributes, self.attach_state && enabled);
        let mut text = Html::new();
        text.text = Some(self.title.clone());
        item.children.push(text);
        if let Some(content) = &self.content {
            button_content_layout(item, content.clone())
        } else {
            item
        }
    }

    /// Render a horizontal segmented tab strip with the `tabs-strip` base class.
    #[must_use]
    pub fn render_strip(
        id: impl Into<Cow<'static, str>>,
        utility_classes: impl Into<Cow<'static, str>>,
        spacing: impl Into<Cow<'static, str>>,
        tabs: Vec<Html>,
    ) -> Html {
        let extra = utility_classes.into();
        let classes: Cow<'static, str> = if extra.is_empty() {
            Cow::Borrowed("tabs-strip")
        } else {
            alloc::format!("tabs-strip {extra}").into()
        };
        let mut strip = Html::view_element(
            "SegmentedControl",
            vec![
                ("id".into(), id.into().into()),
                ("class".into(), classes.into()),
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), spacing.into().into()),
            ],
            false,
        );
        strip.children = tabs;
        strip
    }

    pub(super) fn menu_choice(
        &self,
        name: alloc::string::String,
        key: Cow<'static, str>,
        selected: bool,
        enabled: bool,
    ) -> Html {
        let choice = super::Button::new(name, self.title.clone(), self.action.clone())
            .with_value(key)
            .with_selected(selected)
            .with_utility_classes("menu-item");
        if self.attach_state {
            choice.with_action_state().render(enabled)
        } else {
            choice.render(enabled)
        }
    }

    pub(super) fn render_compact(
        &self,
        value: HtmlText,
        selected: bool,
        enabled: bool,
        icon: Html,
    ) -> Html {
        let mut tab = self.render_enabled(value, selected, enabled);
        tab.attributes
            .push(("class".into(), "button-with-content-trigger".into()));
        button_content_layout(tab, icon)
    }

    pub(super) fn title(&self) -> &str {
        &self.title
    }
}

/// A named horizontal strip of mutually exclusive choices rendered as `SegmentedControl`.
#[derive(Clone, Debug)]
pub struct SegmentedControl {
    id: Cow<'static, str>,
    utility_classes: Cow<'static, str>,
    spacing: Cow<'static, str>,
}

/// Alias for [`SegmentedControl`] used for tab bars.
pub type TabBar = SegmentedControl;

impl SegmentedControl {
    /// Create a segmented control with a stable identifier.
    #[must_use]
    pub fn new(id: impl Into<Cow<'static, str>>) -> Self {
        Self {
            id: id.into(),
            utility_classes: Cow::Borrowed(""),
            spacing: Cow::Borrowed("0"),
        }
    }

    /// Append utility classes to the segmented control container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = classes.into();
        self
    }

    /// Set the horizontal spacing between choices in logical pixels.
    #[must_use]
    pub fn with_spacing(mut self, spacing: impl Into<Cow<'static, str>>) -> Self {
        self.spacing = spacing.into();
        self
    }

    /// Render the segmented control with its ordered choice elements.
    #[must_use]
    pub fn render(&self, items: Vec<Html>) -> Html {
        Tab::render_strip(
            self.id.clone(),
            self.utility_classes.clone(),
            self.spacing.clone(),
            items,
        )
    }
}

/// Reusable state for tab selection, overflow menus, drag reorder, close, and context actions.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TabBarState {
    keys: Vec<String>,
    selected: Option<String>,
    next_id: usize,
    more_open: bool,
    context_target: Option<String>,
}

impl TabBarState {
    /// Create tab bar state from an ordered list of stable tab keys.
    #[must_use]
    pub fn new(keys: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let keys: Vec<String> = keys.into_iter().map(Into::into).collect();
        let selected = keys.first().cloned();
        let next_id = keys.len();
        Self {
            keys,
            selected,
            next_id,
            more_open: false,
            context_target: None,
        }
    }

    /// Return the ordered tab keys.
    #[must_use]
    pub fn keys(&self) -> &[String] {
        &self.keys
    }

    /// Return the currently selected tab key.
    #[must_use]
    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    /// Set the selected tab key directly.
    pub fn set_selected(&mut self, key: Option<String>) {
        self.selected = key;
    }

    /// Select the tab at `index`, clearing selection if `index` is out of bounds, and close overflow.
    pub fn select_at(&mut self, index: usize) {
        self.selected = self.keys.get(index).cloned();
        self.more_open = false;
    }

    /// Return true when the overflow menu is open.
    #[must_use]
    pub const fn is_more_open(&self) -> bool {
        self.more_open
    }

    /// Close the overflow menu.
    pub const fn close_more(&mut self) {
        self.more_open = false;
    }

    /// Toggle the overflow menu open state.
    pub const fn toggle_more(&mut self) {
        self.more_open = !self.more_open;
    }

    /// Return the tab key that currently owns the context menu, if any.
    #[must_use]
    pub fn context_target(&self) -> Option<&str> {
        self.context_target.as_deref()
    }

    /// Return the index of the tab that currently owns the context menu, if any.
    #[must_use]
    pub fn context_index(&self) -> Option<usize> {
        self.keys
            .iter()
            .position(|key| Some(key) == self.context_target.as_ref())
    }

    /// Close any active tab context menu.
    pub fn close_context(&mut self) {
        self.context_target = None;
    }

    /// Append a new sequential tab key, select it, and return the new key.
    pub fn add_tab(&mut self) -> String {
        let key = self.next_id.to_string();
        self.next_id += 1;
        self.keys.push(key.clone());
        self.selected = Some(key.clone());
        self.context_target = None;
        key
    }

    /// Handle drag-reorder (`before`, `after`), keyboard reorder (`previous`, `next`), and `context`.
    pub fn move_tab(
        &mut self,
        command: &str,
        key: &str,
        owns_target: impl Fn(&str) -> bool,
        is_enabled: impl Fn(&str) -> bool,
    ) -> bool {
        let Some(from) = self
            .keys
            .iter()
            .position(|item| item == key && is_enabled(item))
        else {
            return false;
        };
        let Some(target) = self
            .keys
            .iter()
            .position(|item| owns_target(item) && is_enabled(item))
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
                self.context_target = Some(key.to_string());
                return true;
            }
            _ => return false,
        };
        let moved = self.keys.remove(from);
        self.keys.insert(to, moved);
        self.context_target = None;
        true
    }

    /// Apply a tab-bar edit command (`add`, `remove`, `menu`, `close`, `close-others`, `close-right`).
    pub fn edit(&mut self, command: &str) -> bool {
        let active = self
            .keys
            .iter()
            .position(|key| Some(key) == self.selected.as_ref())
            .unwrap_or_default();
        match command {
            "add" => {
                self.add_tab();
                return true;
            }
            "remove" if self.keys.len() > 1 => {
                self.keys.pop();
            }
            "menu" if self.context_target.is_some() => self.context_target = None,
            _ => {
                let Some(index) = self.context_index() else {
                    return false;
                };
                match command {
                    "close" if self.keys.len() > 1 => {
                        self.keys.remove(index);
                    }
                    "close-others" if self.keys.len() > 1 => {
                        self.keys = vec![self.keys[index].clone()];
                    }
                    "close-right" if index + 1 < self.keys.len() => {
                        self.keys.truncate(index + 1);
                    }
                    _ => return false,
                }
            }
        }
        self.selected = self.keys.get(active).or_else(|| self.keys.last()).cloned();
        self.context_target = None;
        true
    }

    /// Apply a tab selection, overflow, reorder, or edit action when owned by this tab bar.
    pub fn apply(
        &mut self,
        value: &str,
        editable: bool,
        owns_key: impl Fn(&str) -> bool,
        owns_menu_key: impl Fn(&str) -> bool,
        is_enabled: impl Fn(&str) -> bool,
    ) -> bool {
        if let Some((command, key)) = value.split_once(':') {
            return editable && self.move_tab(command, key, owns_key, is_enabled);
        }
        if is_enabled(value)
            && self.keys.iter().any(|key| key == value)
            && (owns_key(value) || (self.more_open && owns_menu_key(value)))
        {
            self.selected = Some(value.to_string());
            self.more_open = false;
            self.context_target = None;
            return true;
        }
        if !owns_key(value) {
            return false;
        }
        if value == "more" {
            self.toggle_more();
            return true;
        }
        editable && self.edit(value)
    }
}
