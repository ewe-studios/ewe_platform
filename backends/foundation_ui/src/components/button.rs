use alloc::{borrow::Cow, format, vec};

use foundation_ui_traits::{Html, HtmlText};

/// A named button with an optional activation action.
///
/// WHY: Applications need the same named activation behavior on each host.
/// WHAT: Render a button with an accessible name and optional activation.
/// HOW: Use the shared Button node and omit its action when it is disabled.
#[derive(Clone, Debug)]
pub struct Button {
    name: Cow<'static, str>,
    label: HtmlText,
    action: Option<Cow<'static, str>>,
    utility_classes: Option<Cow<'static, str>>,
    selected: Option<bool>,
    value: Option<HtmlText>,
    attach_state: bool,
    cancel: bool,
}

impl Button {
    /// Hosts use this class to include enabled buttons without actions in keyboard traversal.
    pub const PASSIVE_CLASS: &'static str = "button-passive";

    /// Create a named button.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            action: Some(action.into()),
            ..Self::passive(name, label)
        }
    }

    /// Create a named cancel button that renders as a `CancelButton` element.
    #[must_use]
    pub fn cancel(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self::new(name, label, action).as_cancel()
    }

    /// Create a button that can receive focus without sending an action or view state.
    #[must_use]
    pub fn passive(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            action: None,
            utility_classes: None,
            selected: None,
            value: None,
            attach_state: false,
            cancel: false,
        }
    }

    /// Apply caller-owned utility classes to the button on supported hosts.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    pub(super) fn name(&self) -> &str {
        &self.name
    }

    pub(super) fn append_class(mut self, class: &'static str) -> Self {
        self.utility_classes = Some(match self.utility_classes {
            Some(classes) if !classes.is_empty() => format!("{classes} {class}").into(),
            _ => class.into(),
        });
        self
    }

    /// Expose a persistent selected state on hosts that support pressed buttons.
    #[must_use]
    pub fn with_selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Present this button as a link. The desktop host resolves the key after an accepted tap.
    /// Register the same name and key with a fixed destination at launch.
    #[must_use]
    pub fn as_link(self, key: impl Into<HtmlText>) -> Self {
        self.append_class("external-link").with_value(key)
    }

    /// Render this button as a `CancelButton` element without changing its wire contract.
    #[must_use]
    pub const fn as_cancel(mut self) -> Self {
        self.cancel = true;
        self
    }

    /// Send the caller-owned value with the activation action.
    #[must_use]
    pub fn with_value(mut self, value: impl Into<HtmlText>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Attach signed view state to the activation action.
    #[must_use]
    pub fn with_action_state(mut self) -> Self {
        self.attach_state = true;
        self
    }

    /// Render the button and enable activation when `enabled` is true.
    #[must_use]
    pub fn render(&self, enabled: bool) -> Html {
        let mut attributes = vec![
            ("id".into(), self.name.clone().into()),
            ("a11y_label".into(), self.label.clone()),
            ("enabled".into(), boolean_property(enabled).into()),
        ];
        let classes = match (&self.utility_classes, &self.action) {
            (Some(classes), None) => Some(format!("{classes} {}", Self::PASSIVE_CLASS).into()),
            (None, None) => Some(Cow::Borrowed(Self::PASSIVE_CLASS)),
            (classes, Some(_)) => classes.clone(),
        };
        if let Some(classes) = classes {
            attributes.push(("class".into(), classes.into()));
        }
        if let Some(selected) = self.selected {
            attributes.push(("checked".into(), boolean_property(selected).into()));
        }
        if let Some(value) = &self.value {
            attributes.push(("value".into(), value.clone()));
        }
        let action = self.action.as_ref().filter(|_| enabled);
        if let Some(action) = action {
            attributes.push(("ewe:on:tap".into(), action.clone().into()));
        }
        let tag = if self.cancel {
            "CancelButton"
        } else {
            "Button"
        };
        let mut button =
            Html::view_element(tag, attributes, self.attach_state && action.is_some());
        let mut text = Html::new();
        text.text = Some(self.label.clone());
        button.children.push(text);
        button
    }

    /// Use passive content as the desktop button face.
    /// Preserve the named text button for peers with the original layout.
    #[must_use]
    pub fn render_with_content(&self, content: Html, enabled: bool) -> Html {
        let button = self.clone().append_class("button-with-content-trigger");
        button_content_layout(button.render(enabled), content)
    }
}

/// A named dismiss button that renders the `CancelButton` wire element.
#[derive(Clone, Debug)]
pub struct CancelButton(Button);

impl CancelButton {
    /// Create a named cancel button with a label and activation action.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self(Button::cancel(name, label, action))
    }

    /// Apply caller-owned utility classes to the cancel button on supported hosts.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.0 = self.0.with_utility_classes(classes);
        self
    }

    /// Send the caller-owned value with the activation action.
    #[must_use]
    pub fn with_value(mut self, value: impl Into<HtmlText>) -> Self {
        self.0 = self.0.with_value(value);
        self
    }

    /// Attach signed view state to the activation action.
    #[must_use]
    pub fn with_action_state(mut self) -> Self {
        self.0 = self.0.with_action_state();
        self
    }

    /// Render the `CancelButton` element and enable activation when `enabled` is true.
    #[must_use]
    pub fn render(&self, enabled: bool) -> Html {
        self.0.render(enabled)
    }
}

pub(super) fn button_content_layout(button: Html, content: Html) -> Html {
    let mut layout = Html::view_element(
        "Stack",
        vec![("class".into(), "button-with-content".into())],
        false,
    );
    layout.children.extend([button, content]);
    layout
}

fn boolean_property(value: bool) -> &'static str {
    if value {
        "true"
    } else {
        "false"
    }
}
