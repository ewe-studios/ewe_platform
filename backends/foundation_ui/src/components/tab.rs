use alloc::{borrow::Cow, vec, vec::Vec};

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
