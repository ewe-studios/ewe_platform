use alloc::{borrow::Cow, format, string::ToString, vec, vec::Vec};
use core::f32::consts::{FRAC_PI_2, TAU};

use foundation_ui_traits::{Html, HtmlText};

use super::{
    fields::FOCUS_ON_UPDATE_CLASS,
    visuals::{DrawingCommand, DrawingMark, Icon},
};

/// A named button with an optional activation action.
///
/// WHY: Applications need the same named activation behavior on each host.
/// WHAT: Render a button with an accessible name and optional activation.
/// HOW: Use the shared `Button` node and omit its action when it is disabled.
#[derive(Clone, Debug)]
pub struct Button {
    name: Cow<'static, str>,
    label: HtmlText,
    face: Option<HtmlText>,
    action: Option<Cow<'static, str>>,
    utility_classes: Option<Cow<'static, str>>,
    selected: Option<bool>,
    value: Option<HtmlText>,
    attach_state: bool,
    cancel: bool,
    submit: bool,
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

    /// Create a named submit button that renders as a `SubmitButton` element.
    #[must_use]
    pub fn submit(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self::new(name, label, action).as_submit()
    }

    /// Create a button that can receive focus without sending an action or view state.
    #[must_use]
    pub fn passive(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            face: None,
            action: None,
            utility_classes: None,
            selected: None,
            value: None,
            attach_state: false,
            cancel: false,
            submit: false,
        }
    }

    /// Set visible button text separately from the accessible label.
    #[must_use]
    pub fn with_face(mut self, face: impl Into<HtmlText>) -> Self {
        self.face = Some(face.into());
        self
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

    pub(super) fn prepend_class(mut self, class: &'static str) -> Self {
        self.utility_classes = Some(match self.utility_classes {
            Some(classes) if !classes.is_empty() => format!("{class} {classes}").into(),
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
        self.submit = false;
        self
    }

    /// Render this button as a `SubmitButton` element without changing its wire contract.
    #[must_use]
    pub const fn as_submit(mut self) -> Self {
        self.submit = true;
        self.cancel = false;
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

    /// Request host focus on this button when its enclosing view updates.
    #[must_use]
    pub fn with_focus_on_update(self) -> Self {
        self.append_class(FOCUS_ON_UPDATE_CLASS)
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
        } else if self.submit {
            "SubmitButton"
        } else {
            "Button"
        };
        let mut button = Html::view_element(tag, attributes, self.attach_state && action.is_some());
        let mut text = Html::new();
        text.text = Some(self.face.clone().unwrap_or_else(|| self.label.clone()));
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

    /// Render a square icon element at the requested pixel size.
    #[must_use]
    pub fn icon_asset(
        id: impl Into<Cow<'static, str>>,
        source: impl Into<HtmlText>,
        size: u16,
        classes: impl Into<Cow<'static, str>>,
    ) -> Html {
        let mut image = Icon::new(id, "")
            .with_utility_classes(classes)
            .render(source);
        let size_text: HtmlText = size.to_string().into();
        image.attributes.extend([
            ("width".into(), size_text.clone()),
            ("height".into(), size_text),
        ]);
        image
    }

    /// Compose horizontal button content with optional leading and trailing icons.
    #[must_use]
    pub fn icon_content(
        leading: Option<Html>,
        body: Html,
        trailing: Option<Html>,
        spacing: impl Into<HtmlText>,
        classes: impl Into<Cow<'static, str>>,
    ) -> Html {
        let classes = classes.into();
        let mut attributes = vec![
            ("axis".into(), "horizontal".into()),
            ("spacing".into(), spacing.into()),
        ];
        if !classes.is_empty() {
            attributes.insert(0, ("class".into(), classes.into()));
        }
        let mut face = Html::view_element("Stack", attributes, false);
        if let Some(left) = leading {
            face.children.push(left);
        }
        face.children.push(body);
        if let Some(right) = trailing {
            face.children.push(right);
        }
        face
    }

    /// Render this button with a horizontal face containing optional leading and trailing items.
    #[must_use]
    pub fn render_with_icons(
        &self,
        leading: Option<Html>,
        body: Option<Html>,
        trailing: Option<Html>,
        spacing: impl Into<HtmlText>,
        face_classes: impl Into<Cow<'static, str>>,
        enabled: bool,
    ) -> Html {
        let body = body.unwrap_or_else(|| {
            let mut label = Html::view_element("Text", Vec::new(), false);
            label.children.push(Html {
                text: Some(self.face.clone().unwrap_or_else(|| self.label.clone())),
                ..Html::new()
            });
            label
        });
        let face = Self::icon_content(leading, body, trailing, spacing, face_classes);
        self.render_with_content(face, enabled)
    }

    /// Render a determinate radial progress ring for a progress button.
    #[must_use]
    pub fn progress_ring(
        id: impl Into<Cow<'static, str>>,
        percent: u8,
        track_color: u32,
        fill_color: u32,
        classes: impl Into<Cow<'static, str>>,
    ) -> Html {
        let ring = |value: u8| -> Vec<DrawingCommand> {
            let clamped = value.min(100);
            (0_u8..=32)
                .map(|step| {
                    let angle = TAU * f32::from(step) * f32::from(clamped) / 3200.0 - FRAC_PI_2;
                    let point = [
                        0.5 + 0.425 * libm::cosf(angle),
                        0.5 + 0.425 * libm::sinf(angle),
                    ];
                    if step == 0 {
                        DrawingCommand::Move(point)
                    } else {
                        DrawingCommand::Line(point)
                    }
                })
                .collect()
        };
        Icon::new(id, "")
            .with_utility_classes(classes)
            .render_inline(vec![
                DrawingMark {
                    name: "track".into(),
                    color: track_color,
                    stroke_width: 0.15,
                    commands: ring(100),
                },
                DrawingMark {
                    name: "fill".into(),
                    color: fill_color,
                    stroke_width: 0.15,
                    commands: ring(percent),
                },
            ])
            .unwrap_or_default()
    }

    /// Render a determinate progress indicator button with a radial ring and label.
    #[must_use]
    pub fn render_progress(
        &self,
        percent: u8,
        track_color: u32,
        fill_color: u32,
        ring_classes: impl Into<Cow<'static, str>>,
    ) -> Html {
        let arc = Self::progress_ring(
            format!("{}-ring", self.name),
            percent,
            track_color,
            fill_color,
            ring_classes,
        );
        let mut label = Html::view_element("Text", Vec::new(), false);
        label.children.push(Html {
            text: Some(self.face.clone().unwrap_or_else(|| self.label.clone())),
            ..Html::new()
        });
        let class_list: Cow<'static, str> = match self.utility_classes.as_deref() {
            Some(classes)
                if classes
                    .split_ascii_whitespace()
                    .any(|c| c == "button-demo-progress") =>
            {
                Cow::Owned(classes.into())
            }
            Some(classes) if !classes.is_empty() => {
                format!("button-demo-progress {classes}").into()
            }
            _ => Cow::Borrowed("button-demo-progress"),
        };
        let mut stack = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("class".into(), class_list.into()),
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("spacing".into(), "5".into()),
            ],
            false,
        );
        stack.children.extend([arc, label]);
        stack
    }

    /// Return the edge utility class for an item inside a joined button group.
    #[must_use]
    pub const fn group_edge_class(vertical: bool, index: usize, count: usize) -> &'static str {
        if count <= 1 {
            return "";
        }
        if vertical {
            if index == 0 {
                "joined-top"
            } else if index + 1 == count {
                "joined-bottom"
            } else {
                "joined-middle"
            }
        } else if index == 0 {
            "joined-left"
        } else if index + 1 == count {
            "joined-right"
        } else {
            "joined-center"
        }
    }

    /// Render a joined group container around pre-rendered button elements.
    #[must_use]
    pub fn group(
        vertical: bool,
        classes: impl Into<Cow<'static, str>>,
        items: impl IntoIterator<Item = Html>,
    ) -> Html {
        let classes = classes.into();
        let axis = if vertical { "vertical" } else { "horizontal" };
        let mut attributes = vec![("axis".into(), axis.into()), ("spacing".into(), "0".into())];
        if !classes.is_empty() {
            attributes.insert(0, ("class".into(), classes.into()));
        }
        let mut stack = Html::view_element("Stack", attributes, false);
        stack.children.extend(items);
        stack
    }

    /// Render buttons as a joined group and attach edge classes automatically.
    #[must_use]
    pub fn joined_group(
        vertical: bool,
        classes: impl Into<Cow<'static, str>>,
        items: impl IntoIterator<Item = (Self, bool)>,
    ) -> Html {
        let entries: Vec<(Self, bool)> = items.into_iter().collect();
        let count = entries.len();
        let rendered = entries
            .into_iter()
            .enumerate()
            .map(|(index, (button, enabled))| {
                let edge = Self::group_edge_class(vertical, index, count);
                if edge.is_empty() {
                    button.render(enabled)
                } else {
                    button.append_class(edge).render(enabled)
                }
            });
        Self::group(vertical, classes, rendered)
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

    /// Set visible button text separately from the accessible label.
    #[must_use]
    pub fn with_face(mut self, face: impl Into<HtmlText>) -> Self {
        self.0 = self.0.with_face(face);
        self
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

/// A named submit button that renders the `SubmitButton` wire element.
#[derive(Clone, Debug)]
pub struct SubmitButton(Button);

impl SubmitButton {
    /// Create a named submit button with a label and activation action.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self(Button::submit(name, label, action))
    }

    /// Set visible button text separately from the accessible label.
    #[must_use]
    pub fn with_face(mut self, face: impl Into<HtmlText>) -> Self {
        self.0 = self.0.with_face(face);
        self
    }

    /// Apply caller-owned utility classes to the submit button on supported hosts.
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

    /// Render the `SubmitButton` element and enable activation when `enabled` is true.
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
