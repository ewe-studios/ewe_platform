use alloc::{borrow::Cow, vec};

use foundation_ui_traits::{Html, HtmlText};

use super::button::button_content_layout;

/// A named choice in a tab strip or its overflow menu.
#[derive(Clone, Debug)]
pub struct Tab {
    name: Cow<'static, str>,
    title: HtmlText,
    action: Cow<'static, str>,
    attach_state: bool,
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
        }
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
        if enabled {
            attributes.push(("ewe:on:tap".into(), self.action.clone().into()));
        } else {
            attributes.push(("enabled".into(), "false".into()));
        }
        let mut item = Html::view_element("Button", attributes, self.attach_state && enabled);
        let mut text = Html::new();
        text.text = Some(self.title.clone());
        item.children.push(text);
        item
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
