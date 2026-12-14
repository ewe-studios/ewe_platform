use alloc::{borrow::Cow, vec};

use foundation_ui_traits::{Html, HtmlText};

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
        let selected = if selected { "true" } else { "false" };
        let mut item = Html::view_element(
            "Button",
            vec![
                ("id".into(), self.name.clone().into()),
                ("a11y_label".into(), self.title.clone()),
                ("checked".into(), selected.into()),
                ("value".into(), value.into()),
                ("ewe:on:tap".into(), self.action.clone().into()),
            ],
            self.attach_state,
        );
        let mut text = Html::new();
        text.text = Some(self.title.clone());
        item.children.push(text);
        item
    }
}
