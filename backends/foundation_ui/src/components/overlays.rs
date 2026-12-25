//! Named overlays and feedback for application views.

use alloc::{borrow::Cow, format, string::String, vec, vec::Vec};
use core::f32::consts::{FRAC_PI_2, TAU};

use foundation_ui_traits::{
    drawing::{Drawing, DrawingFit},
    Html, HtmlText,
};

use super::{
    collections::{named, text},
    visuals::{DrawingCommand, DrawingMark, Icon},
    Button, Dialog,
};

fn with_class(mut node: Html, classes: impl Into<HtmlText>) -> Html {
    node.attributes.push(("class".into(), classes.into()));
    node
}

fn append_class(node: &mut Html, extra: &str) {
    if extra.is_empty() {
        return;
    }
    if let Some((_, current)) = node
        .attributes
        .iter_mut()
        .find(|(attribute, _)| attribute.name() == Some("class"))
    {
        if current.is_empty() {
            *current = String::from(extra).into();
        } else {
            *current = format!("{} {extra}", current.as_ref()).into();
        }
    } else {
        node.attributes.push(("class".into(), String::from(extra).into()));
    }
}

fn join_classes(base: &str, extra: Option<&str>) -> String {
    match extra {
        Some(extra) if !extra.is_empty() => format!("{base} {extra}"),
        _ => String::from(base),
    }
}

fn status(
    name: Cow<'static, str>,
    label: HtmlText,
    classes: &'static str,
    content: HtmlText,
) -> Html {
    let mut node = with_class(named("Text", name, Some(label)), classes);
    let mut value = Html::new();
    value.text = Some(content);
    node.children.push(value);
    node
}

/// The severity of an inline alert.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Severity {
    /// General information.
    Information,
    /// A completed or successful condition.
    Success,
    /// A condition that may need attention.
    Warning,
    /// A failure that needs attention.
    Error,
}

impl Severity {
    const fn classes(self) -> &'static str {
        match self {
            Self::Information => "alert alert-information",
            Self::Success => "alert alert-success",
            Self::Warning => "alert alert-warning",
            Self::Error => "alert alert-error",
        }
    }

    const fn icon_spec(self) -> (&'static str, &'static str) {
        match self {
            Self::Information => ("Info", "alert-icon-information"),
            Self::Success => ("CircleCheck", "alert-icon-success"),
            Self::Warning => ("TriangleAlert", "alert-icon-warning"),
            Self::Error => ("CircleX", "alert-icon-error"),
        }
    }
}

/// The container layout of an inline alert.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AlertLayout {
    /// A rounded card with top-aligned icon and body.
    #[default]
    Card,
    /// A full-width banner with vertically centered icon and body.
    Banner,
}

impl AlertLayout {
    const fn class(self) -> &'static str {
        match self {
            Self::Card => "alert-card",
            Self::Banner => "alert-banner",
        }
    }

    const fn align(self) -> &'static str {
        match self {
            Self::Card => "start",
            Self::Banner => "center",
        }
    }
}

/// The padding and spacing density of an inline alert.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AlertDensity {
    /// Tight padding and compact spacing.
    XSmall,
    /// Compact padding and spacing.
    Small,
    /// Standard padding and spacing.
    #[default]
    Medium,
    /// Generous padding and spacing.
    Large,
}

impl AlertDensity {
    const fn class(self) -> &'static str {
        match self {
            Self::XSmall => "alert-xsmall",
            Self::Small => "alert-small",
            Self::Medium => "alert-medium",
            Self::Large => "alert-large",
        }
    }

    const fn spacing(self) -> &'static str {
        match self {
            Self::XSmall | Self::Small => "6",
            Self::Medium | Self::Large => "12",
        }
    }
}

/// A named inline alert with an optional dismiss command.
#[derive(Clone, Debug)]
pub struct Alert {
    name: Cow<'static, str>,
    severity: Severity,
    label: HtmlText,
    title: Option<HtmlText>,
    dismiss: Option<Button>,
    layout: Option<AlertLayout>,
    density: Option<AlertDensity>,
    severity_icon: bool,
    icon_color: Option<u32>,
    custom_icon: Option<Html>,
    bullets: Vec<Html>,
    frame_classes: Option<Cow<'static, str>>,
    body_classes: Option<Cow<'static, str>>,
    title_classes: Option<Cow<'static, str>>,
    message_classes: Option<Cow<'static, str>>,
    icon_classes: Option<Cow<'static, str>>,
    bullet_row_classes: Option<Cow<'static, str>>,
    bullet_marker_classes: Option<Cow<'static, str>>,
    bullet_text_classes: Option<Cow<'static, str>>,
}

impl Alert {
    /// Set the alert name, severity, and visible message.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        severity: Severity,
        label: impl Into<HtmlText>,
    ) -> Self {
        Self {
            name: name.into(),
            severity,
            label: label.into(),
            title: None,
            dismiss: None,
            layout: None,
            density: None,
            severity_icon: false,
            icon_color: None,
            custom_icon: None,
            bullets: Vec::new(),
            frame_classes: None,
            body_classes: None,
            title_classes: None,
            message_classes: None,
            icon_classes: None,
            bullet_row_classes: None,
            bullet_marker_classes: None,
            bullet_text_classes: None,
        }
    }

    /// Add an optional heading above the alert message.
    #[must_use]
    pub fn with_title(mut self, title: impl Into<HtmlText>) -> Self {
        let title = title.into();
        if !title.is_empty() {
            self.title = Some(title);
        }
        self
    }

    /// Choose the card or banner layout for the outer alert frame.
    #[must_use]
    pub const fn with_layout(mut self, layout: AlertLayout) -> Self {
        self.layout = Some(layout);
        self
    }

    /// Set the spacing and padding density of the outer alert frame.
    #[must_use]
    pub const fn with_density(mut self, density: AlertDensity) -> Self {
        self.density = Some(density);
        self
    }

    /// Render the default vector icon for this alert severity.
    #[must_use]
    pub const fn with_severity_icon(mut self) -> Self {
        self.severity_icon = true;
        self
    }

    /// Override the RGBA stroke color of the default severity icon.
    #[must_use]
    pub const fn with_icon_color(mut self, color: u32) -> Self {
        self.icon_color = Some(color);
        self
    }

    /// Supply a custom leading icon element instead of the severity icon.
    #[must_use]
    pub fn with_icon(mut self, icon: Html) -> Self {
        self.custom_icon = Some(icon);
        self
    }

    /// Append a named bullet item below the alert message.
    #[must_use]
    pub fn with_bullet(
        mut self,
        id: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
    ) -> Self {
        let mut node = named("Text", id.into(), None);
        if let Some(classes) = self.bullet_text_classes.as_deref() {
            append_class(&mut node, classes);
        }
        let mut value = Html::new();
        value.text = Some(label.into());
        node.children.push(value);
        self.bullets.push(self.wrap_bullet(node));
        self
    }

    /// Append custom rich content as a bullet row below the alert message.
    #[must_use]
    pub fn with_bullet_content(mut self, content: Html) -> Self {
        self.bullets.push(self.wrap_bullet(content));
        self
    }

    /// Add utility classes to bullet rows, bullet markers, and text items.
    #[must_use]
    pub fn with_bullet_utility_classes(
        mut self,
        row: impl Into<Cow<'static, str>>,
        marker: impl Into<Cow<'static, str>>,
        text_classes: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.bullet_row_classes = Some(row.into());
        self.bullet_marker_classes = Some(marker.into());
        self.bullet_text_classes = Some(text_classes.into());
        self
    }

    /// Add utility classes to the outer alert frame.
    #[must_use]
    pub fn with_frame_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.frame_classes = Some(classes.into());
        self
    }

    /// Add utility classes to the alert body stack.
    #[must_use]
    pub fn with_body_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.body_classes = Some(classes.into());
        self
    }

    /// Add utility classes to the alert title text.
    #[must_use]
    pub fn with_title_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.title_classes = Some(classes.into());
        self
    }

    /// Add utility classes to the alert message text.
    #[must_use]
    pub fn with_message_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.message_classes = Some(classes.into());
        self
    }

    /// Add utility classes to the leading alert icon.
    #[must_use]
    pub fn with_icon_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.icon_classes = Some(classes.into());
        self
    }

    /// Add the command that dismisses this alert.
    #[must_use]
    pub fn with_dismiss(
        mut self,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.dismiss = Some(Button::new(format!("{}-dismiss", self.name), label, action));
        self
    }

    /// Attach a caller-configured dismiss button to this alert.
    #[must_use]
    pub fn with_dismiss_button(mut self, button: Button) -> Self {
        self.dismiss = Some(button);
        self
    }

    fn wrap_bullet(&self, content: Html) -> Html {
        let row_classes = join_classes("alert-bullet", self.bullet_row_classes.as_deref());
        let marker_classes =
            join_classes("alert-bullet-marker", self.bullet_marker_classes.as_deref());
        let mut marker = with_class(text("•".into()), marker_classes);
        let _ = &mut marker;
        let mut row = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), "6".into()),
                ("class".into(), row_classes.into()),
            ],
            false,
        );
        row.children.extend([marker, content]);
        row
    }

    fn render_severity_icon(&self) -> Option<Html> {
        let (label, icon_class) = self.severity.icon_spec();
        let (icon, color) = match self.icon_color {
            Some(explicit) => (Icon::new(format!("{}-icon", self.name), label), explicit),
            None => (
                Icon::new(format!("{}-icon", self.name), label).with_utility_classes(icon_class),
                0xFF,
            ),
        };
        let mut commands = match self.severity {
            Severity::Information => vec![
                DrawingCommand::Move([0.5, 0.45]),
                DrawingCommand::Line([0.5, 0.75]),
                DrawingCommand::Move([0.5, 0.24]),
                DrawingCommand::Line([0.5, 0.31]),
            ],
            Severity::Success => vec![
                DrawingCommand::Move([0.27, 0.51]),
                DrawingCommand::Line([0.44, 0.67]),
                DrawingCommand::Line([0.74, 0.34]),
            ],
            Severity::Warning => vec![
                DrawingCommand::Move([0.50, 0.06]),
                DrawingCommand::Line([0.96, 0.9]),
                DrawingCommand::Line([0.04, 0.9]),
                DrawingCommand::Close,
                DrawingCommand::Move([0.5, 0.34]),
                DrawingCommand::Line([0.5, 0.6]),
                DrawingCommand::Move([0.5, 0.7]),
                DrawingCommand::Line([0.5, 0.76]),
            ],
            Severity::Error => vec![
                DrawingCommand::Move([0.32, 0.32]),
                DrawingCommand::Line([0.68, 0.68]),
                DrawingCommand::Move([0.68, 0.32]),
                DrawingCommand::Line([0.32, 0.68]),
            ],
        };
        if !matches!(self.severity, Severity::Warning) {
            commands.extend([
                DrawingCommand::Move([0.5, 0.06]),
                DrawingCommand::Cubic([0.74, 0.06], [0.94, 0.26], [0.94, 0.5]),
                DrawingCommand::Cubic([0.94, 0.74], [0.74, 0.94], [0.5, 0.94]),
                DrawingCommand::Cubic([0.26, 0.94], [0.06, 0.74], [0.06, 0.5]),
                DrawingCommand::Cubic([0.06, 0.26], [0.26, 0.06], [0.5, 0.06]),
                DrawingCommand::Close,
            ]);
        }
        icon.render_inline(vec![DrawingMark {
            name: String::from(label),
            color,
            stroke_width: 0.075,
            commands,
        }])
    }

    fn is_structured(&self) -> bool {
        self.title.is_some()
            || !self.bullets.is_empty()
            || self.body_classes.is_some()
            || self.title_classes.is_some()
            || self.message_classes.is_some()
            || self.is_framed()
    }

    fn is_framed(&self) -> bool {
        self.layout.is_some()
            || self.density.is_some()
            || self.severity_icon
            || self.custom_icon.is_some()
            || self.frame_classes.is_some()
            || self.icon_classes.is_some()
    }

    /// Render the message and its optional command.
    #[must_use]
    pub fn render(&self) -> Html {
        let body_classes = join_classes(self.severity.classes(), self.body_classes.as_deref());
        let mut group = with_class(
            named("Stack", self.name.clone(), Some(self.label.clone())),
            body_classes,
        );
        if self.is_structured() {
            if let Some(title) = &self.title {
                let mut title_node = named("Text", format!("{}-title", self.name), None);
                let classes = join_classes("alert-title", self.title_classes.as_deref());
                append_class(&mut title_node, &classes);
                let mut value = Html::new();
                value.text = Some(title.clone());
                title_node.children.push(value);
                group.children.push(title_node);
            }
            let mut message_node = named("Text", format!("{}-message", self.name), None);
            let classes = join_classes("alert-message", self.message_classes.as_deref());
            append_class(&mut message_node, &classes);
            let mut value = Html::new();
            value.text = Some(self.label.clone());
            message_node.children.push(value);
            group.children.push(message_node);
            group.children.extend(self.bullets.iter().cloned());
            if !self.is_framed() {
                if let Some(button) = &self.dismiss {
                    group.children.push(button.render(true));
                }
                return group;
            }
        } else {
            group.children.push(text(self.label.clone()));
            if let Some(button) = &self.dismiss {
                group.children.push(button.render(true));
            }
            return group;
        }

        let layout = self.layout.unwrap_or_default();
        let density = self.density.unwrap_or_default();
        let mut frame_classes = format!(
            "alert-frame {} {}",
            layout.class(),
            density.class()
        );
        if let Some(extra) = self.frame_classes.as_deref() {
            if !extra.is_empty() {
                frame_classes.push(' ');
                frame_classes.push_str(extra);
            }
        }
        let mut frame = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-frame", self.name).into()),
                ("axis".into(), "horizontal".into()),
                ("align".into(), layout.align().into()),
                ("spacing".into(), density.spacing().into()),
                ("class".into(), frame_classes.into()),
            ],
            false,
        );
        let icon = if let Some(custom) = &self.custom_icon {
            Some(custom.clone())
        } else if self.severity_icon {
            self.render_severity_icon()
        } else {
            None
        };
        if let Some(mut icon) = icon {
            if let Some(extra) = self.icon_classes.as_deref() {
                append_class(&mut icon, extra);
            }
            frame.children.push(icon);
        }
        frame.children.push(group);
        if let Some(button) = &self.dismiss {
            frame.children.push(button.render(true));
        }
        frame
    }
}

/// The user's reason for closing a confirmation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CloseReason {
    /// Cancel the operation.
    Cancel,
    /// Confirm the operation.
    Confirm,
    /// Request dismissal with the Escape key.
    Escape,
    /// Press the surface outside the content.
    Backdrop,
}

/// Placement of an optional icon in an alert dialog header.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AlertDialogIconPlacement {
    /// Beside the title and message at the leading edge.
    #[default]
    Leading,
    /// Centered above the title and message.
    TopCentered,
}

/// Arrangement of action buttons in an alert dialog footer.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AlertDialogFooterLayout {
    /// Cancel precedes confirm in a horizontal row.
    #[default]
    Horizontal,
    /// Confirm precedes cancel in a vertical stack.
    Vertical,
}

/// Application-owned open state for a named urgent decision.
#[derive(Clone, Debug)]
pub struct AlertDialog {
    name: Cow<'static, str>,
    surface: Dialog,
    open: bool,
    utility_classes: Option<Cow<'static, str>>,
    header_icon: Option<(Html, AlertDialogIconPlacement)>,
    close_button: Option<(Button, Option<Html>)>,
    header_classes: Option<Cow<'static, str>>,
    body_classes: Option<Cow<'static, str>>,
    content_classes: Option<Cow<'static, str>>,
    footer_layout: AlertDialogFooterLayout,
    footer_classes: Option<Cow<'static, str>>,
}

impl AlertDialog {
    /// Define the alert's name and accessible title.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        let name = name.into();
        Self {
            surface: Dialog::new(name.clone(), label),
            name,
            open: false,
            utility_classes: None,
            header_icon: None,
            close_button: None,
            header_classes: None,
            body_classes: None,
            content_classes: None,
            footer_layout: AlertDialogFooterLayout::Horizontal,
            footer_classes: None,
        }
    }

    /// Add utility classes to the modal container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Place an icon beside or above the alert dialog copy.
    #[must_use]
    pub fn with_header_icon(
        mut self,
        icon: Html,
        placement: AlertDialogIconPlacement,
    ) -> Self {
        self.header_icon = Some((icon, placement));
        self
    }

    /// Add a trailing close button with optional glyph content to the header.
    #[must_use]
    pub fn with_close_button(mut self, button: Button, icon: Option<Html>) -> Self {
        self.close_button = Some((button, icon));
        self
    }

    /// Add utility classes to the header wrapper.
    #[must_use]
    pub fn with_header_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.header_classes = Some(classes.into());
        self
    }

    /// Add utility classes to the scrollable body container.
    #[must_use]
    pub fn with_body_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.body_classes = Some(classes.into());
        self
    }

    /// Add utility classes to the inner dialog layout stack.
    #[must_use]
    pub fn with_content_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.content_classes = Some(classes.into());
        self
    }

    /// Set how footer action buttons are arranged.
    #[must_use]
    pub const fn with_footer_layout(mut self, layout: AlertDialogFooterLayout) -> Self {
        self.footer_layout = layout;
        self
    }

    /// Add utility classes to the footer container.
    #[must_use]
    pub fn with_footer_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.footer_classes = Some(classes.into());
        self
    }

    /// Open the confirmation.
    pub const fn open(&mut self) {
        self.open = true;
    }

    /// Request closure. Backdrop presses leave the confirmation open.
    pub fn close(&mut self, reason: CloseReason, allow: impl FnOnce(CloseReason) -> bool) -> bool {
        if !self.open || matches!(reason, CloseReason::Backdrop) || !allow(reason) {
            return false;
        }
        self.open = false;
        true
    }

    /// Render the active modal with its caller-owned confirmation and cancel controls.
    #[must_use]
    pub fn render(&self, content: Html) -> Option<Html> {
        self.open.then(|| {
            let classes = join_classes("alert-dialog", self.utility_classes.as_deref());
            with_class(self.surface.render(content), classes)
        })
    }

    /// Render the active modal with a composed header, scrollable body, and footer bar.
    #[must_use]
    pub fn render_layout(
        &self,
        copy: Html,
        confirm: Html,
        cancel: Option<Html>,
    ) -> Option<Html> {
        if !self.open {
            return None;
        }
        let prefix = self.name.strip_suffix("-modal").unwrap_or(&self.name);
        let header = self.compose_header(copy);
        let body_classes = join_classes("alert-dialog-body", self.body_classes.as_deref());
        let mut body = Html::view_element(
            "Scroll",
            vec![
                ("id".into(), format!("{prefix}-body").into()),
                ("class".into(), body_classes.into()),
            ],
            false,
        );
        body.children.push(header);

        let footer_classes = join_classes("alert-dialog-footer", self.footer_classes.as_deref());
        let mut footer_attrs = vec![
            ("id".into(), format!("{prefix}-footer").into()),
            ("class".into(), footer_classes.into()),
            ("spacing".into(), "8".into()),
        ];
        if matches!(self.footer_layout, AlertDialogFooterLayout::Horizontal) {
            footer_attrs.push(("axis".into(), "horizontal".into()));
        }
        let mut footer = Html::view_element("Stack", footer_attrs, false);
        match self.footer_layout {
            AlertDialogFooterLayout::Horizontal => {
                if let Some(cancel) = cancel {
                    footer.children.push(cancel);
                }
                footer.children.push(confirm);
            }
            AlertDialogFooterLayout::Vertical => {
                footer.children.push(confirm);
                if let Some(cancel) = cancel {
                    footer.children.push(cancel);
                }
            }
        }

        let content_classes = join_classes("alert-dialog-content", self.content_classes.as_deref());
        let mut content = Html::view_element(
            "Stack",
            vec![("class".into(), content_classes.into())],
            false,
        );
        content.children.extend([body, footer]);
        self.render(content)
    }

    fn compose_header(&self, mut copy: Html) -> Html {
        let close = self.close_button.as_ref().map(|(button, icon)| match icon {
            Some(glyph) => button.render_with_content(glyph.clone(), true),
            None => button.render(true),
        });
        match (&self.header_icon, close) {
            (Some((icon, AlertDialogIconPlacement::Leading)), close) => {
                let classes = join_classes("alert-dialog-header", self.header_classes.as_deref());
                let mut stack = Html::view_element(
                    "Stack",
                    vec![
                        ("class".into(), classes.into()),
                        ("axis".into(), "horizontal".into()),
                        ("align".into(), "start".into()),
                        ("spacing".into(), "8".into()),
                    ],
                    false,
                );
                stack.children.extend([icon.clone(), copy]);
                if let Some(close) = close {
                    stack.children.push(close);
                }
                stack
            }
            (Some((icon, AlertDialogIconPlacement::TopCentered)), close) => {
                let classes = join_classes("alert-dialog-header", self.header_classes.as_deref());
                let mut stack = Html::view_element(
                    "Stack",
                    vec![
                        ("class".into(), classes.into()),
                        ("align".into(), "center".into()),
                        ("spacing".into(), "8".into()),
                    ],
                    false,
                );
                if let Some(close) = close {
                    stack.children.push(close);
                }
                stack.children.extend([icon.clone(), copy]);
                stack
            }
            (None, Some(close)) => {
                let classes = join_classes("alert-dialog-header", self.header_classes.as_deref());
                let mut stack = Html::view_element(
                    "Stack",
                    vec![
                        ("class".into(), classes.into()),
                        ("axis".into(), "horizontal".into()),
                        ("align".into(), "start".into()),
                        ("spacing".into(), "8".into()),
                    ],
                    false,
                );
                stack.children.extend([copy, close]);
                stack
            }
            (None, None) => {
                if let Some(extra) = self.header_classes.as_deref() {
                    append_class(&mut copy, extra);
                }
                copy
            }
        }
    }
}

/// Marks supporting content whose desktop host controls pointer and keyboard visibility.
pub const DESKTOP_OVERLAY_TRIGGER_CLASS: &str = "desktop-overlay-trigger";

/// Reusable headless overlay surface with sizing, dismissal, focus, and motion controls.
#[expect(
    clippy::struct_excessive_bools,
    reason = "Independent overlay open, desktop trigger, dismissal, and focus flags"
)]
#[derive(Clone, Debug)]
pub struct Panel {
    anchor: Option<Cow<'static, str>>,
    name: Cow<'static, str>,
    label: HtmlText,
    open: bool,
    desktop_trigger: bool,
    width: Option<HtmlText>,
    max_width: Option<HtmlText>,
    height: Option<HtmlText>,
    max_height: Option<HtmlText>,
    overlay_closable: bool,
    escape_dismiss: bool,
    auto_focus: bool,
    motion_classes: Option<Cow<'static, str>>,
    utility_classes: Option<Cow<'static, str>>,
}

impl Panel {
    /// Create a closed overlay panel with a stable identifier and accessible label.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            anchor: None,
            name: name.into(),
            label: label.into(),
            open: false,
            desktop_trigger: false,
            width: None,
            max_width: None,
            height: None,
            max_height: None,
            overlay_closable: true,
            escape_dismiss: true,
            auto_focus: false,
            motion_classes: None,
            utility_classes: None,
        }
    }

    /// Attach this panel to a named trigger on hosts that support anchored overlays.
    #[must_use]
    pub fn with_anchor(mut self, trigger: impl Into<Cow<'static, str>>) -> Self {
        self.anchor = Some(trigger.into());
        self
    }

    /// Set the panel width attribute.
    #[must_use]
    pub fn with_width(mut self, width: impl Into<HtmlText>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Set the panel maximum width attribute.
    #[must_use]
    pub fn with_max_width(mut self, max_width: impl Into<HtmlText>) -> Self {
        self.max_width = Some(max_width.into());
        self
    }

    /// Set the panel height attribute.
    #[must_use]
    pub fn with_height(mut self, height: impl Into<HtmlText>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// Set the panel maximum height attribute.
    #[must_use]
    pub fn with_max_height(mut self, max_height: impl Into<HtmlText>) -> Self {
        self.max_height = Some(max_height.into());
        self
    }

    /// Control whether pressing outside the panel dismisses it.
    #[must_use]
    pub const fn with_overlay_closable(mut self, enabled: bool) -> Self {
        self.overlay_closable = enabled;
        self
    }

    /// Alias for [`Self::with_overlay_closable`] controlling outside-click dismissal.
    #[must_use]
    pub const fn with_dismiss_on_outside_click(self, enabled: bool) -> Self {
        self.with_overlay_closable(enabled)
    }

    /// Update whether pressing outside the panel dismisses it.
    pub const fn set_overlay_closable(&mut self, enabled: bool) {
        self.overlay_closable = enabled;
    }

    /// Control whether the Escape key dismisses this panel.
    #[must_use]
    pub const fn with_escape_dismiss(mut self, enabled: bool) -> Self {
        self.escape_dismiss = enabled;
        self
    }

    /// Control whether opening this panel requests initial focus.
    #[must_use]
    pub const fn with_auto_focus(mut self, enabled: bool) -> Self {
        self.auto_focus = enabled;
        self
    }

    /// Set entrance and exit motion utility classes on the panel surface.
    #[must_use]
    pub fn with_motion_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.motion_classes = Some(classes.into());
        self
    }

    /// Add utility classes to the panel surface.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Return the stable panel identifier.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Return true when the panel is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Return true when outside clicks dismiss the panel.
    #[must_use]
    pub const fn is_overlay_closable(&self) -> bool {
        self.overlay_closable
    }

    /// Alias for [`Self::is_overlay_closable`].
    #[must_use]
    pub const fn dismiss_on_outside_click(&self) -> bool {
        self.overlay_closable
    }

    /// Return true when Escape dismisses the panel.
    #[must_use]
    pub const fn is_escape_dismissible(&self) -> bool {
        self.escape_dismiss
    }

    /// Return true when the panel requests initial focus on open.
    #[must_use]
    pub const fn is_auto_focus(&self) -> bool {
        self.auto_focus
    }

    /// Show this panel and report whether its open state changed.
    pub fn open(&mut self) -> bool {
        self.update(true)
    }

    /// Hide this panel and report whether its open state changed.
    pub fn dismiss(&mut self) -> bool {
        self.update(false)
    }

    /// Request closure according to the close reason and dismissal rules.
    pub fn close(&mut self, reason: CloseReason) -> bool {
        if !self.open {
            return false;
        }
        if matches!(reason, CloseReason::Backdrop) && !self.overlay_closable {
            return false;
        }
        if matches!(reason, CloseReason::Escape) && !self.escape_dismiss {
            return false;
        }
        self.update(false)
    }

    fn update(&mut self, open: bool) -> bool {
        let changed = open != self.open;
        self.open = open;
        changed
    }

    fn apply_panel_attributes(&self, view: &mut Html, include_policy_classes: bool) {
        if let Some(width) = &self.width {
            view.attributes.push(("width".into(), width.clone()));
        }
        if let Some(max_width) = &self.max_width {
            view.attributes
                .push(("max_width".into(), max_width.clone()));
        }
        if let Some(height) = &self.height {
            view.attributes.push(("height".into(), height.clone()));
        }
        if let Some(max_height) = &self.max_height {
            view.attributes
                .push(("max_height".into(), max_height.clone()));
        }
        if include_policy_classes {
            append_class(
                view,
                if self.overlay_closable {
                    "panel-closable"
                } else {
                    "panel-locked"
                },
            );
            if self.escape_dismiss {
                append_class(view, "popup-escape-dismiss");
            }
        }
        if self.auto_focus {
            append_class(view, "popup-initial-focus");
        }
        if let Some(motion) = self.motion_classes.as_deref() {
            append_class(view, motion);
        }
        if let Some(extra) = self.utility_classes.as_deref() {
            append_class(view, extra);
        }
    }

    fn render_surface(&self, kind: &'static str, classes: &'static str, content: Html) -> Option<Html> {
        let local = self.desktop_trigger && self.anchor.is_some();
        (self.open || local).then(|| {
            let classes = if local {
                format!("{classes} {DESKTOP_OVERLAY_TRIGGER_CLASS}")
            } else {
                String::from(classes)
            };
            let mut view = with_class(
                named(kind, self.name.clone(), Some(self.label.clone())),
                popup_class(&classes, self.anchor.as_deref()),
            );
            self.apply_panel_attributes(&mut view, false);
            view.children.push(content);
            view
        })
    }

    /// Render the open overlay panel with sizing, dismissal, focus, and motion attributes.
    #[must_use]
    pub fn render(&self, content: Html) -> Option<Html> {
        let local = self.desktop_trigger && self.anchor.is_some();
        (self.open || local).then(|| {
            let classes = if local {
                format!("panel {DESKTOP_OVERLAY_TRIGGER_CLASS}")
            } else {
                String::from("panel")
            };
            let mut view = with_class(
                named("Stack", self.name.clone(), Some(self.label.clone())),
                popup_class(&classes, self.anchor.as_deref()),
            );
            self.apply_panel_attributes(&mut view, true);
            view.children.push(content);
            view
        })
    }
}

type Popup = Panel;

fn popup_class(classes: &str, anchor: Option<&str>) -> HtmlText {
    match anchor {
        Some(anchor) => format!("{classes} popup-anchor-{anchor}").into(),
        None => String::from(classes).into(),
    }
}

/// A help card that stays open when a pointer moves into its content.
#[derive(Clone, Debug)]
pub struct HoverCard {
    surface: Popup,
    in_trigger: bool,
    in_content: bool,
    placement: Option<TooltipPlacement>,
    open_delay_ms: Option<u64>,
    close_delay_ms: Option<u64>,
    utility_classes: Option<Cow<'static, str>>,
}

impl HoverCard {
    /// Define the name and accessible label of a supporting card.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            surface: Popup::new(name, label),
            in_trigger: false,
            in_content: false,
            placement: None,
            open_delay_ms: None,
            close_delay_ms: None,
            utility_classes: None,
        }
    }

    /// Attach this surface to a named trigger on hosts that support anchored overlays.
    #[must_use]
    pub fn with_anchor(mut self, trigger: impl Into<Cow<'static, str>>) -> Self {
        self.surface.anchor = Some(trigger.into());
        self
    }

    /// Attach native desktop pointer and keyboard visibility to a named trigger.
    #[must_use]
    pub fn with_desktop_trigger(mut self, trigger: impl Into<Cow<'static, str>>) -> Self {
        self.surface.anchor = Some(trigger.into());
        self.surface.desktop_trigger = true;
        self
    }

    /// Set the preferred placement relative to the trigger.
    #[must_use]
    pub const fn with_placement(mut self, placement: TooltipPlacement) -> Self {
        self.placement = Some(placement);
        self
    }

    /// Set the pointer dwell delay in milliseconds before the card opens.
    #[must_use]
    pub const fn with_open_delay_ms(mut self, delay_ms: u64) -> Self {
        self.open_delay_ms = Some(delay_ms);
        self
    }

    /// Set the pointer departure delay in milliseconds before the card closes.
    #[must_use]
    pub const fn with_close_delay_ms(mut self, delay_ms: u64) -> Self {
        self.close_delay_ms = Some(delay_ms);
        self
    }

    /// Add caller-owned utility classes to the card container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Open the card from its trigger or an explicit action.
    pub fn open(&mut self) {
        self.in_trigger = true;
        self.surface.update(true);
    }

    /// Preserve the card during pointer movement into its body.
    pub fn enter_content(&mut self) {
        self.in_content = true;
    }

    /// Close the card when neither its trigger nor its content retains the pointer.
    pub fn leave_trigger(&mut self) {
        self.in_trigger = false;
        self.surface.update(self.in_content);
    }

    /// Close the card when its body loses the pointer and the trigger has no pointer.
    pub fn leave_content(&mut self) {
        self.in_content = false;
        self.surface.update(self.in_trigger);
    }

    /// Dismiss the card, regardless of the pointer position.
    pub fn dismiss(&mut self) {
        self.in_trigger = false;
        self.in_content = false;
        self.surface.update(false);
    }

    /// Render the supporting content while active.
    #[must_use]
    pub fn render(&self, content: Html) -> Option<Html> {
        if !self.surface.desktop_trigger
            && self.placement.is_none()
            && self.open_delay_ms.is_none()
            && self.close_delay_ms.is_none()
            && self.utility_classes.is_none()
        {
            return self.surface.render_surface("Stack", "hover-card", content);
        }
        let mut view = self.surface.render_surface("Stack", "hover-card", content)?;
        if self.surface.desktop_trigger {
            let open_ms = self.open_delay_ms.unwrap_or(600);
            let close_ms = self.close_delay_ms.unwrap_or(300);
            append_class(
                &mut view,
                &format!("tooltip-delay-{open_ms} hover-close-delay-{close_ms} popup-gap-4"),
            );
        } else {
            if let Some(open_ms) = self.open_delay_ms {
                append_class(&mut view, &format!("tooltip-delay-{open_ms}"));
            }
            if let Some(close_ms) = self.close_delay_ms {
                append_class(&mut view, &format!("hover-close-delay-{close_ms}"));
            }
        }
        if let Some(placement) = self.placement {
            append_class(&mut view, placement.class());
        }
        if let Some(extra) = self.utility_classes.as_deref() {
            append_class(&mut view, extra);
        }
        Some(view)
    }
}

/// Edge placement of a notification stack on screen.
pub type NotificationPlacement = TooltipPlacement;

/// Semantic kind of a notification card.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum NotificationKind {
    /// Neutral notification without a semantic icon.
    #[default]
    Plain,
    /// Informational notification.
    Info,
    /// Success notification.
    Success,
    /// Warning notification.
    Warning,
    /// Error notification.
    Error,
}

impl NotificationKind {
    const fn class(self) -> &'static str {
        match self {
            Self::Plain => "notification-plain",
            Self::Info => "notification-info",
            Self::Success => "notification-success",
            Self::Warning => "notification-warning",
            Self::Error => "notification-error",
        }
    }

    const fn icon_class(self) -> &'static str {
        match self {
            Self::Plain => "notification-icon-plain",
            Self::Info => "notification-icon-info",
            Self::Success => "notification-icon-success",
            Self::Warning => "notification-icon-warning",
            Self::Error => "notification-icon-error",
        }
    }
}

/// Icon asset paths used by notification cards.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NotificationIcons {
    /// Info icon path.
    pub info: Cow<'static, str>,
    /// Success icon path.
    pub success: Cow<'static, str>,
    /// Warning icon path.
    pub warning: Cow<'static, str>,
    /// Error icon path.
    pub error: Cow<'static, str>,
    /// Close button icon path.
    pub close: Cow<'static, str>,
}

impl NotificationIcons {
    /// Build icon asset paths under a shared asset prefix.
    #[must_use]
    pub fn from_root(root: &str) -> Self {
        let root = root.trim_end_matches('/');
        Self {
            info: format!("{root}/info.svg").into(),
            success: format!("{root}/circle-check.svg").into(),
            warning: format!("{root}/triangle-alert.svg").into(),
            error: format!("{root}/circle-x.svg").into(),
            close: format!("{root}/close.svg").into(),
        }
    }
}

impl Default for NotificationIcons {
    fn default() -> Self {
        Self::from_root("/explorer-media")
    }
}

/// A single structured notification card entry.
#[derive(Clone, Debug)]
pub struct NotificationItem {
    key: String,
    kind: NotificationKind,
    title: Option<HtmlText>,
    message: Option<HtmlText>,
    custom_content: Option<Html>,
    placement: Option<NotificationPlacement>,
    manual: bool,
    explicit_key: bool,
    auto_dismiss_ms: Option<u64>,
    action: Option<Button>,
    click_action: Option<(Cow<'static, str>, HtmlText)>,
    close_action: Option<(Cow<'static, str>, HtmlText)>,
    icons: NotificationIcons,
}

impl NotificationItem {
    /// Create a notification item identified by its unique key and semantic kind.
    #[must_use]
    pub fn new(key: impl Into<String>, kind: NotificationKind) -> Self {
        Self {
            key: key.into(),
            kind,
            title: None,
            message: None,
            custom_content: None,
            placement: None,
            manual: false,
            explicit_key: false,
            auto_dismiss_ms: Some(5000),
            action: None,
            click_action: None,
            close_action: None,
            icons: NotificationIcons::default(),
        }
    }

    /// Return the unique key of this notification item.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }

    /// Return the semantic kind of this notification item.
    #[must_use]
    pub const fn kind(&self) -> NotificationKind {
        self.kind
    }

    /// Set an optional title displayed above the notification body.
    #[must_use]
    pub fn with_title(mut self, title: impl Into<HtmlText>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Set the supporting message text for this notification.
    #[must_use]
    pub fn with_message(mut self, message: impl Into<HtmlText>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Replace the standard body and icon with application-owned content.
    #[must_use]
    pub fn with_custom_content(mut self, content: Html) -> Self {
        self.custom_content = Some(content);
        self
    }

    /// Override the global stack placement for this notification alone.
    #[must_use]
    pub const fn with_placement(mut self, placement: NotificationPlacement) -> Self {
        self.placement = Some(placement);
        self
    }

    /// Mark this notification as manually closed so it stays until dismissed.
    #[must_use]
    pub const fn with_manual(mut self, manual: bool) -> Self {
        self.manual = manual;
        if manual {
            self.auto_dismiss_ms = None;
        }
        self
    }

    /// Protect this keyed notification from replacement by untagged type-unique notices.
    #[must_use]
    pub const fn with_explicit_key(mut self, explicit: bool) -> Self {
        self.explicit_key = explicit;
        self
    }

    /// Set or clear automatic dismissal delay in milliseconds.
    #[must_use]
    pub const fn with_auto_dismiss_ms(mut self, delay_ms: Option<u64>) -> Self {
        self.auto_dismiss_ms = delay_ms;
        self
    }

    /// Attach an inline trailing action button inside the notification card.
    #[must_use]
    pub fn with_action(mut self, action: Button) -> Self {
        self.action = Some(action);
        self
    }

    /// Set the action invoked when the user activates the notification body.
    #[must_use]
    pub fn with_click_action(
        mut self,
        action: impl Into<Cow<'static, str>>,
        value: impl Into<HtmlText>,
    ) -> Self {
        self.click_action = Some((action.into(), value.into()));
        self
    }

    /// Set the action invoked when the user activates the close button or timer expires.
    #[must_use]
    pub fn with_close_action(
        mut self,
        action: impl Into<Cow<'static, str>>,
        value: impl Into<HtmlText>,
    ) -> Self {
        self.close_action = Some((action.into(), value.into()));
        self
    }

    /// Override the icon asset paths used by this notification.
    #[must_use]
    pub fn with_icons(mut self, icons: NotificationIcons) -> Self {
        self.icons = icons;
        self
    }

    fn render_card(&self, width_class: &str) -> Html {
        let mut classes = format!(
            "notification-card hover-group {} {}",
            self.kind.class(),
            width_class
        );
        if let Some(delay_ms) = self.auto_dismiss_ms {
            use core::fmt::Write;
            let _ = write!(classes, " toast-auto-ms-{delay_ms}");
        }
        if self.click_action.is_some() {
            classes.push_str(" pressable notification-clickable");
        }
        let mut attrs = vec![
            ("id".into(), self.key.clone().into()),
            ("class".into(), classes.into()),
            ("axis".into(), "horizontal".into()),
            ("align".into(), "start".into()),
            ("spacing".into(), "12".into()),
        ];
        if let Some((action, value)) = &self.click_action {
            attrs.push(("value".into(), value.clone()));
            attrs.push(("ewe:on:tap".into(), action.clone().into()));
        }
        let mut card = Html::view_element("Stack", attrs, false);

        if let Some(icon) = self.render_leading_icon() {
            card.children.push(icon);
        }
        card.children.push(self.render_card_body());
        if let Some(action) = &self.action {
            card.children.push(
                action
                    .clone()
                    .append_class("notification-inline-action")
                    .render(true),
            );
        }
        self.append_close_controls(&mut card);
        card
    }

    fn render_leading_icon(&self) -> Option<Html> {
        if self.custom_content.is_some() {
            return None;
        }
        let src = match self.kind {
            NotificationKind::Plain => return None,
            NotificationKind::Info => self.icons.info.clone(),
            NotificationKind::Success => self.icons.success.clone(),
            NotificationKind::Warning => self.icons.warning.clone(),
            NotificationKind::Error => self.icons.error.clone(),
        };
        let mut icon = Icon::new(format!("{}-icon", self.key), "")
            .with_utility_classes(format!(
                "icon-tint notification-icon {}",
                self.kind.icon_class()
            ))
            .render(src);
        icon.attributes
            .extend([("width".into(), "16".into()), ("height".into(), "16".into())]);
        Some(icon)
    }

    fn render_card_body(&self) -> Html {
        let mut body = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-body", self.key).into()),
                ("class".into(), "notification-body".into()),
                ("spacing".into(), "4".into()),
            ],
            false,
        );
        if let Some(custom) = &self.custom_content {
            body.children.push(custom.clone());
            return body;
        }
        if let Some(title) = &self.title {
            let mut node = named("Text", format!("{}-title", self.key), None);
            node.attributes
                .push(("class".into(), "notification-title".into()));
            let mut content = Html::new();
            content.text = Some(title.clone());
            node.children.push(content);
            body.children.push(node);
        }
        if let Some(message) = &self.message {
            let mut node = named("Text", format!("{}-message", self.key), None);
            node.attributes
                .push(("class".into(), "notification-message".into()));
            let mut content = Html::new();
            content.text = Some(message.clone());
            node.children.push(content);
            body.children.push(node);
        }
        body
    }

    fn append_close_controls(&self, card: &mut Html) {
        let Some((action, value)) = &self.close_action else {
            return;
        };
        let mut cross = Icon::new(format!("{}-close-icon", self.key), "")
            .with_utility_classes("icon-tint notification-close-icon")
            .render(self.icons.close.clone());
        cross
            .attributes
            .extend([("width".into(), "14".into()), ("height".into(), "14".into())]);
        let close_btn = Button::new(format!("{}-close", self.key), "Close", action.clone())
            .with_value(value.clone())
            .with_utility_classes("notification-close hover-only")
            .render_with_content(cross, true);
        card.children.push(close_btn);
        if self.auto_dismiss_ms.is_some() {
            let expire = Button::new(format!("{}-expire", self.key), "Expire", action.clone())
                .with_value(value.clone())
                .with_utility_classes("toast-expire")
                .render(true);
            card.children.push(expire);
        }
    }
}

fn toast_placement_class(placement: NotificationPlacement) -> &'static str {
    match placement {
        NotificationPlacement::TopLeft => "toast-top-left",
        NotificationPlacement::TopCenter => "toast-top-center",
        NotificationPlacement::TopRight => "toast-top-right",
        NotificationPlacement::BottomLeft => "toast-bottom-left",
        NotificationPlacement::BottomCenter => "toast-bottom-center",
        NotificationPlacement::BottomRight => "toast-bottom-right",
        NotificationPlacement::LeftCenter => "toast-left-center",
        NotificationPlacement::RightCenter => "toast-right-center",
    }
}

fn toast_placement_token(placement: NotificationPlacement) -> &'static str {
    match placement {
        NotificationPlacement::TopLeft => "top-left",
        NotificationPlacement::TopCenter => "top-center",
        NotificationPlacement::TopRight => "top-right",
        NotificationPlacement::BottomLeft => "bottom-left",
        NotificationPlacement::BottomCenter => "bottom-center",
        NotificationPlacement::BottomRight => "bottom-right",
        NotificationPlacement::LeftCenter => "left-center",
        NotificationPlacement::RightCenter => "right-center",
    }
}

/// A named collection of active notifications keyed by event.
#[derive(Clone, Debug)]
pub struct Notification {
    name: Cow<'static, str>,
    active: Vec<(String, HtmlText)>,
    items: Vec<NotificationItem>,
    placement: NotificationPlacement,
    max_items: usize,
}

impl Notification {
    /// Create an empty named notification group.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>) -> Self {
        Self {
            name: name.into(),
            active: Vec::new(),
            items: Vec::new(),
            placement: NotificationPlacement::TopRight,
            max_items: 10,
        }
    }

    /// Set the default screen edge placement for notifications in this stack.
    #[must_use]
    pub const fn with_placement(mut self, placement: NotificationPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Update the default screen edge placement.
    pub const fn set_placement(&mut self, placement: NotificationPlacement) {
        self.placement = placement;
    }

    /// Return the default screen edge placement.
    #[must_use]
    pub const fn placement(&self) -> NotificationPlacement {
        self.placement
    }

    /// Set the maximum number of visible notifications.
    #[must_use]
    pub const fn with_max_items(mut self, max_items: usize) -> Self {
        self.max_items = if max_items == 0 { 1 } else { max_items };
        self
    }

    /// Update the maximum number of visible notifications.
    pub const fn set_max_items(&mut self, max_items: usize) {
        self.max_items = if max_items == 0 { 1 } else { max_items };
    }

    /// Return the maximum number of visible notifications.
    #[must_use]
    pub const fn max_items(&self) -> usize {
        self.max_items
    }

    /// Add one notification. A key already in the group stays unchanged.
    pub fn push(&mut self, key: impl Into<String>, label: impl Into<HtmlText>) -> bool {
        let key = key.into();
        if self.active.iter().any(|(active, _)| active == &key) {
            return false;
        }
        self.active.push((key, label.into()));
        true
    }

    /// Insert or replace a structured notification by key and move it to newest.
    pub fn upsert_item(&mut self, item: NotificationItem) -> bool {
        let replaced = self.items.iter().any(|existing| existing.key == item.key);
        self.items.retain(|existing| existing.key != item.key);
        self.items.push(item);
        replaced
    }

    /// Replace any unkeyed notification of the same semantic kind and move it to newest.
    pub fn replace_by_kind(&mut self, item: NotificationItem) -> bool {
        let replaced = self
            .items
            .iter()
            .any(|existing| existing.kind == item.kind && !existing.explicit_key);
        self.items
            .retain(|existing| existing.kind != item.kind || existing.explicit_key);
        self.items.push(item);
        replaced
    }

    /// Remove the current notification for this event.
    pub fn dismiss(&mut self, key: &str) -> bool {
        let previous = self.active.len();
        self.active.retain(|(active, _)| active != key);
        let item_previous = self.items.len();
        self.items.retain(|item| item.key != key);
        previous != self.active.len() || item_previous != self.items.len()
    }

    /// Remove only manually closed notifications while keeping other persistent notices.
    pub fn dismiss_manual(&mut self) -> usize {
        let previous = self.items.len();
        self.items.retain(|item| !item.manual);
        previous - self.items.len()
    }

    /// Return true when a structured item with the supplied key is active.
    #[must_use]
    pub fn has_item(&self, key: &str) -> bool {
        self.items.iter().any(|item| item.key == key)
    }

    /// Return the visible structured items capped at `max_items` with newest items first.
    #[must_use]
    pub fn visible_items(&self) -> Vec<&NotificationItem> {
        let skip = self.items.len().saturating_sub(self.max_items);
        self.items.iter().skip(skip).rev().collect()
    }

    /// Render the current notifications in delivery order.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut group = named("Stack", self.name.clone(), None);
        group
            .children
            .extend(self.active.iter().map(|(key, label)| {
                status(
                    key.clone().into(),
                    label.clone(),
                    "notification live-region-polite",
                    label.clone(),
                )
            }));
        group
    }

    /// Render structured notifications grouped by effective edge placement.
    #[must_use]
    pub fn render_stacks(&self) -> Html {
        let visible = self.visible_items();
        let mut group = named("Stack", self.name.clone(), None);
        let placements = [
            NotificationPlacement::TopLeft,
            NotificationPlacement::TopCenter,
            NotificationPlacement::TopRight,
            NotificationPlacement::LeftCenter,
            NotificationPlacement::RightCenter,
            NotificationPlacement::BottomLeft,
            NotificationPlacement::BottomCenter,
            NotificationPlacement::BottomRight,
        ];
        for placement in placements {
            let cards: Vec<&NotificationItem> = visible
                .iter()
                .copied()
                .filter(|item| item.placement.unwrap_or(self.placement) == placement)
                .collect();
            if cards.is_empty() {
                continue;
            }
            let mut stack = Html::view_element(
                "Stack",
                vec![
                    (
                        "id".into(),
                        format!("{}-{}", self.name, toast_placement_token(placement)).into(),
                    ),
                    (
                        "class".into(),
                        format!("notification-stack {}", toast_placement_class(placement)).into(),
                    ),
                ],
                false,
            );
            for (index, item) in cards.into_iter().enumerate() {
                let width_class = match index {
                    0 => "notification-depth-0",
                    1 => "notification-depth-1",
                    _ => "notification-depth-2",
                };
                stack.children.push(item.render_card(width_class));
            }
            group.children.push(stack);
        }
        group
    }
}

/// Preferred placement of a popover relative to its trigger.
pub type PopoverPlacement = TooltipPlacement;

/// A named nonmodal surface with application-owned visibility.
#[derive(Clone, Debug)]
pub struct Popover {
    panel: Panel,
    placement: Option<PopoverPlacement>,
    arrow: bool,
    arrow_id: Option<Cow<'static, str>>,
    utility_classes: Option<Cow<'static, str>>,
}

impl Popover {
    /// Define the surface name and the label for its supporting content.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            panel: Panel::new(name, label),
            placement: None,
            arrow: false,
            arrow_id: None,
            utility_classes: None,
        }
    }

    /// Attach this surface to a named trigger on hosts that support anchored overlays.
    #[must_use]
    pub fn with_anchor(mut self, trigger: impl Into<Cow<'static, str>>) -> Self {
        self.panel = self.panel.with_anchor(trigger);
        self
    }

    /// Set the preferred placement relative to the trigger.
    #[must_use]
    pub const fn with_placement(mut self, placement: PopoverPlacement) -> Self {
        self.placement = Some(placement);
        self
    }

    /// Enable or disable the directional arrow tip for the configured placement.
    #[must_use]
    pub const fn with_arrow(mut self, enabled: bool) -> Self {
        self.arrow = enabled;
        self
    }

    /// Override the element identifier used for the directional arrow tip.
    #[must_use]
    pub fn with_arrow_id(mut self, id: impl Into<Cow<'static, str>>) -> Self {
        self.arrow_id = Some(id.into());
        self
    }

    /// Set the popover width attribute via its underlying [`Panel`].
    #[must_use]
    pub fn with_width(mut self, width: impl Into<HtmlText>) -> Self {
        self.panel = self.panel.with_width(width);
        self
    }

    /// Set the popover maximum width attribute via its underlying [`Panel`].
    #[must_use]
    pub fn with_max_width(mut self, max_width: impl Into<HtmlText>) -> Self {
        self.panel = self.panel.with_max_width(max_width);
        self
    }

    /// Set the popover height attribute via its underlying [`Panel`].
    #[must_use]
    pub fn with_height(mut self, height: impl Into<HtmlText>) -> Self {
        self.panel = self.panel.with_height(height);
        self
    }

    /// Set the popover maximum height attribute via its underlying [`Panel`].
    #[must_use]
    pub fn with_max_height(mut self, max_height: impl Into<HtmlText>) -> Self {
        self.panel = self.panel.with_max_height(max_height);
        self
    }

    /// Control whether pressing outside the popover dismisses it.
    #[must_use]
    pub const fn with_overlay_closable(mut self, enabled: bool) -> Self {
        self.panel.overlay_closable = enabled;
        self
    }

    /// Alias for [`Self::with_overlay_closable`] controlling outside-click dismissal.
    #[must_use]
    pub const fn with_dismiss_on_outside_click(self, enabled: bool) -> Self {
        self.with_overlay_closable(enabled)
    }

    /// Control whether the Escape key dismisses this popover.
    #[must_use]
    pub const fn with_escape_dismiss(mut self, enabled: bool) -> Self {
        self.panel.escape_dismiss = enabled;
        self
    }

    /// Control whether opening this popover requests initial focus.
    #[must_use]
    pub const fn with_auto_focus(mut self, enabled: bool) -> Self {
        self.panel.auto_focus = enabled;
        self
    }

    /// Set entrance and exit motion utility classes on the popover surface.
    #[must_use]
    pub fn with_motion_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.panel = self.panel.with_motion_classes(classes);
        self
    }

    /// Add utility classes to the popover container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Borrow the composed [`Panel`] state and layout settings.
    #[must_use]
    pub const fn panel(&self) -> &Panel {
        &self.panel
    }

    /// Show this popover.
    pub fn open(&mut self) -> bool {
        self.panel.open()
    }

    /// Close this popover.
    pub fn dismiss(&mut self) -> bool {
        self.panel.dismiss()
    }

    /// Request closure according to the close reason and dismissal policy.
    pub fn close(&mut self, reason: CloseReason) -> bool {
        self.panel.close(reason)
    }

    /// Build the directional arrow tip node when arrow display and placement are both set.
    #[must_use]
    pub fn tip(&self) -> Option<Html> {
        if !self.arrow {
            return None;
        }
        let placement = self.placement?;
        let symbol = match placement {
            TooltipPlacement::LeftCenter => "◀",
            TooltipPlacement::RightCenter => "▶",
            TooltipPlacement::BottomLeft
            | TooltipPlacement::BottomCenter
            | TooltipPlacement::BottomRight => "▼",
            TooltipPlacement::TopLeft
            | TooltipPlacement::TopCenter
            | TooltipPlacement::TopRight => "▲",
        };
        let id = self
            .arrow_id
            .clone()
            .unwrap_or_else(|| format!("{}-tip", self.panel.name).into());
        let mut tip = Html::view_element(
            "Stack",
            vec![
                ("id".into(), id.into()),
                (
                    "class".into(),
                    format!("popup-tip {}", placement.class()).into(),
                ),
            ],
            false,
        );
        tip.children.push(text(symbol.into()));
        Some(tip)
    }

    /// Present the supplied form or informational content while open.
    #[must_use]
    pub fn render(&self, mut content: Html) -> Option<Html> {
        if let Some(tip) = self.tip() {
            if content
                .tag
                .as_ref()
                .is_some_and(|tag| tag.name() == Some("Stack"))
            {
                content.children.insert(0, tip);
            } else {
                let mut wrapper = Html::view_element("Stack", Vec::new(), false);
                wrapper.children.extend([tip, content]);
                content = wrapper;
            }
        }
        let mut view = self.panel.render_surface("Stack", "popover", content)?;
        if let Some(placement) = self.placement {
            append_class(&mut view, placement.class());
        }
        if !self.panel.overlay_closable {
            append_class(&mut view, "panel-locked");
        }
        if let Some(extra) = self.utility_classes.as_deref() {
            append_class(&mut view, extra);
        }
        Some(view)
    }
}

/// The appearance of a progress indicator.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProgressFormat {
    /// A fill that grows in a line.
    Linear,
    /// A fill that moves around a circle.
    Radial,
}

/// The state of one named transfer.
#[derive(Clone, Debug)]
pub struct Progress {
    name: Cow<'static, str>,
    label: HtmlText,
    percent: Option<u8>,
    cancelled: bool,
    track_color: Option<u32>,
    fill_color: Option<u32>,
}

impl Progress {
    const DEFAULT_TRACK_ALPHA: u32 = 0x33;
    const DEFAULT_FILL_ALPHA: u32 = 0xFF;

    /// Start with an unknown total and no reported progress.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            percent: None,
            cancelled: false,
            track_color: None,
            fill_color: None,
        }
    }

    /// Set the initial measured progress.
    #[must_use]
    pub fn with_value(mut self, value: u64, total: u64) -> Self {
        self.update(value, total);
        self
    }

    /// Override the track and fill RGBA colors for surface rendering.
    #[must_use]
    pub const fn with_track_colors(mut self, track_color: u32, fill_color: u32) -> Self {
        self.track_color = Some(track_color);
        self.fill_color = Some(fill_color);
        self
    }

    /// Record measured progress until this transfer is cancelled.
    pub fn update(&mut self, value: u64, total: u64) -> bool {
        if self.cancelled || total == 0 {
            return false;
        }
        let scale = u128::from(value.min(total)) * 100 / u128::from(total);
        let next = u8::try_from(scale).ok();
        let changed = self.percent != next;
        self.percent = next;
        changed
    }

    /// Mark the transfer as cancelled and discard its percentage.
    pub const fn cancel(&mut self) {
        self.cancelled = true;
        self.percent = None;
    }

    /// Return measured progress, or no value for unknown and cancelled states.
    #[must_use]
    pub const fn percent(&self) -> Option<u8> {
        self.percent
    }

    /// Render one shared status value for either appearance.
    #[must_use]
    pub fn render(&self, format: ProgressFormat) -> Html {
        let classes = match format {
            ProgressFormat::Linear => "progress progress-linear",
            ProgressFormat::Radial => "progress progress-radial",
        };
        let value = match (self.cancelled, self.percent) {
            (true, _) => "Cancelled".into(),
            (false, Some(percent)) => format!("{percent}%").into(),
            (false, None) => self.label.clone(),
        };
        status(self.name.clone(), self.label.clone(), classes, value)
    }

    /// Render the linear bar or circular ring `DrawingSurface` for the current progress.
    #[must_use]
    pub fn render_track(
        &self,
        name: impl Into<Cow<'static, str>>,
        format: ProgressFormat,
    ) -> Html {
        let percent = if self.cancelled {
            0
        } else {
            self.percent.unwrap_or(0)
        };
        let circular = matches!(format, ProgressFormat::Radial);
        let mark = |mark_name: &str, color: u32, value: u8| {
            let fraction = f32::from(value) / 100.;
            let commands = if circular {
                (0_u8..=64)
                    .map(|step| {
                        let angle = TAU * fraction * f32::from(step) / 64. - FRAC_PI_2;
                        let point = [0.5 + 0.46 * libm::cosf(angle), 0.5 + 0.46 * libm::sinf(angle)];
                        if step == 0 {
                            DrawingCommand::Move(point)
                        } else {
                            DrawingCommand::Line(point)
                        }
                    })
                    .collect()
            } else {
                vec![
                    DrawingCommand::Move([0., 0.5]),
                    DrawingCommand::Line([fraction, 0.5]),
                ]
            };
            DrawingMark {
                name: mark_name.into(),
                color,
                stroke_width: if circular { 0.0625 } else { 1. },
                commands,
            }
        };
        let themed = self.track_color.is_none() && self.fill_color.is_none();
        let track_color = self.track_color.unwrap_or(Self::DEFAULT_TRACK_ALPHA);
        let fill_color = self.fill_color.unwrap_or(Self::DEFAULT_FILL_ALPHA);
        let mut marks = vec![mark("track", track_color, 100)];
        if percent > 0 {
            marks.push(mark("fill", fill_color, percent));
        }
        let drawing = Drawing {
            fit: DrawingFit::Stretch,
            marks,
        };
        let (width, height) = if circular {
            ("80", "80")
        } else {
            ("100%", "8")
        };
        let classes = if !themed {
            "icon"
        } else if circular {
            "icon progress-track progress-radial"
        } else {
            "icon progress-track progress-linear"
        };
        Html::view_element(
            "DrawingSurface",
            vec![
                ("id".into(), name.into().into()),
                ("class".into(), classes.into()),
                ("width".into(), width.into()),
                ("height".into(), height.into()),
                ("drawing".into(), drawing.to_attribute().into()),
            ],
            false,
        )
    }
}

/// A determinate radial progress ring with value and vector drawing support.
#[derive(Clone, Debug)]
pub struct ProgressRing {
    name: Cow<'static, str>,
    label: Option<HtmlText>,
    percent: u8,
    track_color: Option<u32>,
    fill_color: Option<u32>,
    utility_classes: Option<Cow<'static, str>>,
}

impl ProgressRing {
    /// Create a named progress ring clamped to the inclusive 0 through 100 range.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, percent: u8) -> Self {
        Self {
            name: name.into(),
            label: None,
            percent: percent.min(100),
            track_color: None,
            fill_color: None,
            utility_classes: None,
        }
    }

    /// Attach an accessible label to the progress ring.
    #[must_use]
    pub fn with_label(mut self, label: impl Into<HtmlText>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Override the track and fill RGBA colors for vector drawing.
    #[must_use]
    pub const fn with_colors(mut self, track_color: u32, fill_color: u32) -> Self {
        self.track_color = Some(track_color);
        self.fill_color = Some(fill_color);
        self
    }

    /// Append utility classes to the progress ring element.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Return the clamped completion percentage.
    #[must_use]
    pub const fn percent(&self) -> u8 {
        self.percent
    }

    /// Render the semantic progress ring element with its `value` attribute.
    #[must_use]
    pub fn render(&self) -> Html {
        let classes = join_classes("progress-ring", self.utility_classes.as_deref());
        let mut attrs = vec![
            ("id".into(), self.name.clone().into()),
            ("class".into(), classes.into()),
            ("value".into(), alloc::string::ToString::to_string(&self.percent).into()),
        ];
        if let Some(label) = &self.label {
            attrs.push(("a11y_label".into(), label.clone()));
        }
        Html::view_element("Stack", attrs, false)
    }

    /// Render the progress ring as a radial `DrawingSurface`.
    #[must_use]
    pub fn render_drawing(&self) -> Html {
        let mut progress = Progress::new(
            self.name.clone(),
            self.label.clone().unwrap_or_else(|| "".into()),
        )
        .with_value(u64::from(self.percent), 100);
        if let (Some(track), Some(fill)) = (self.track_color, self.fill_color) {
            progress = progress.with_track_colors(track, fill);
        }
        let mut surface = progress.render_track(self.name.clone(), ProgressFormat::Radial);
        if let Some(extra) = self.utility_classes.as_deref() {
            append_class(&mut surface, extra);
        }
        surface
    }
}

/// The logical or physical edge from which a sheet opens.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SheetEdge {
    /// The start edge in the reading direction.
    Start,
    /// The end edge in the reading direction.
    End,
    /// The top edge of the surface.
    Top,
    /// The physical left edge of the surface.
    Left,
    /// The physical right edge of the surface.
    Right,
    /// The bottom edge of the surface.
    Bottom,
}

impl SheetEdge {
    const fn class(self) -> &'static str {
        match self {
            Self::Start => "sheet-start",
            Self::End => "sheet-end",
            Self::Top => "sheet-top",
            Self::Left => "sheet-left",
            Self::Right => "sheet-right",
            Self::Bottom => "sheet-bottom",
        }
    }
}

/// A sheet with an independent application-owned open state.
#[derive(Clone, Debug)]
pub struct Sheet {
    panel: Panel,
    edge: SheetEdge,
    overlay: bool,
    utility_classes: Option<Cow<'static, str>>,
    header_classes: Option<Cow<'static, str>>,
    body_classes: Option<Cow<'static, str>>,
    footer_classes: Option<Cow<'static, str>>,
}

impl Sheet {
    /// Define the name, accessible title, and edge.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        edge: SheetEdge,
    ) -> Self {
        Self {
            panel: Panel::new(name, label),
            edge,
            overlay: true,
            utility_classes: None,
            header_classes: None,
            body_classes: None,
            footer_classes: None,
        }
    }

    /// Control whether a backdrop dims the application while the sheet is open.
    #[must_use]
    pub const fn with_overlay(mut self, enabled: bool) -> Self {
        self.overlay = enabled;
        self
    }

    /// Control whether pressing the backdrop requests sheet dismissal.
    #[must_use]
    pub const fn with_overlay_closable(mut self, enabled: bool) -> Self {
        self.panel.overlay_closable = enabled;
        self
    }

    /// Alias for [`Self::with_overlay_closable`] controlling outside-click dismissal.
    #[must_use]
    pub const fn with_dismiss_on_outside_click(self, enabled: bool) -> Self {
        self.with_overlay_closable(enabled)
    }

    /// Set the sheet width attribute via its underlying [`Panel`].
    #[must_use]
    pub fn with_width(mut self, width: impl Into<HtmlText>) -> Self {
        self.panel = self.panel.with_width(width);
        self
    }

    /// Set the sheet maximum width attribute via its underlying [`Panel`].
    #[must_use]
    pub fn with_max_width(mut self, max_width: impl Into<HtmlText>) -> Self {
        self.panel = self.panel.with_max_width(max_width);
        self
    }

    /// Set the sheet height attribute via its underlying [`Panel`].
    #[must_use]
    pub fn with_height(mut self, height: impl Into<HtmlText>) -> Self {
        self.panel = self.panel.with_height(height);
        self
    }

    /// Set the sheet maximum height attribute via its underlying [`Panel`].
    #[must_use]
    pub fn with_max_height(mut self, max_height: impl Into<HtmlText>) -> Self {
        self.panel = self.panel.with_max_height(max_height);
        self
    }

    /// Control whether the Escape key dismisses this sheet.
    #[must_use]
    pub const fn with_escape_dismiss(mut self, enabled: bool) -> Self {
        self.panel.escape_dismiss = enabled;
        self
    }

    /// Control whether opening this sheet requests initial focus.
    #[must_use]
    pub const fn with_auto_focus(mut self, enabled: bool) -> Self {
        self.panel.auto_focus = enabled;
        self
    }

    /// Set entrance and exit motion utility classes on the sheet surface.
    #[must_use]
    pub fn with_motion_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.panel = self.panel.with_motion_classes(classes);
        self
    }

    /// Add utility classes to the sheet modal surface.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Add utility classes to the composed sheet header.
    #[must_use]
    pub fn with_header_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.header_classes = Some(classes.into());
        self
    }

    /// Add utility classes to the composed scrollable sheet body.
    #[must_use]
    pub fn with_body_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.body_classes = Some(classes.into());
        self
    }

    /// Add utility classes to the composed sheet footer.
    #[must_use]
    pub fn with_footer_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.footer_classes = Some(classes.into());
        self
    }

    /// Borrow the composed [`Panel`] state and layout settings.
    #[must_use]
    pub const fn panel(&self) -> &Panel {
        &self.panel
    }

    /// Update the edge used by this sheet.
    pub const fn set_edge(&mut self, edge: SheetEdge) {
        self.edge = edge;
    }

    /// Update whether the backdrop overlay is shown while open.
    pub const fn set_overlay(&mut self, enabled: bool) {
        self.overlay = enabled;
    }

    /// Update whether backdrop presses dismiss this sheet.
    pub const fn set_overlay_closable(&mut self, enabled: bool) {
        self.panel.set_overlay_closable(enabled);
    }

    /// Return whether the sheet is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.panel.is_open()
    }

    /// Return the configured placement edge.
    #[must_use]
    pub const fn edge(&self) -> SheetEdge {
        self.edge
    }

    /// Return whether the sheet displays a backdrop overlay.
    #[must_use]
    pub const fn has_overlay(&self) -> bool {
        self.overlay
    }

    /// Return whether backdrop presses dismiss the sheet.
    #[must_use]
    pub const fn is_overlay_closable(&self) -> bool {
        self.panel.is_overlay_closable()
    }

    /// Mark the sheet visible.
    pub fn open(&mut self) -> bool {
        self.panel.open()
    }

    /// Mark the sheet hidden.
    pub fn dismiss(&mut self) -> bool {
        self.panel.dismiss()
    }

    /// Request closure according to the user's close reason and backdrop policy.
    pub fn close(&mut self, reason: CloseReason) -> bool {
        self.panel.close(reason)
    }

    /// Render the active sheet with caller-provided content.
    #[must_use]
    pub fn render(&self, content: Html) -> Option<Html> {
        let overlay_class = if self.overlay {
            "sheet-overlay"
        } else {
            "sheet-no-overlay"
        };
        let closable_class = if self.panel.is_overlay_closable() {
            "sheet-overlay-closable"
        } else {
            "sheet-overlay-locked"
        };
        let mut view = self.panel.render_surface("Modal", "sheet", content)?;
        append_class(&mut view, self.edge.class());
        append_class(&mut view, overlay_class);
        append_class(&mut view, closable_class);
        if let Some(extra) = self.utility_classes.as_deref() {
            append_class(&mut view, extra);
        }
        Some(view)
    }

    /// Render the active sheet with optional header, scrollable body, and optional footer.
    #[must_use]
    pub fn render_layout(
        &self,
        header: Option<Html>,
        body: Html,
        footer: Option<Html>,
    ) -> Option<Html> {
        if !self.panel.is_open() {
            return None;
        }
        let prefix = self
            .panel
            .name
            .strip_suffix("-panel")
            .unwrap_or(&self.panel.name);
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{prefix}-content").into()),
                ("class".into(), "sheet-content".into()),
            ],
            false,
        );
        if let Some(mut header) = header {
            if let Some(extra) = self.header_classes.as_deref() {
                append_class(&mut header, extra);
            }
            container.children.push(header);
        }
        let body_classes = join_classes("sheet-body", self.body_classes.as_deref());
        let mut scroll = Html::view_element(
            "Scroll",
            vec![
                ("id".into(), format!("{prefix}-body").into()),
                ("class".into(), body_classes.into()),
            ],
            false,
        );
        scroll.children.push(body);
        container.children.push(scroll);
        if let Some(mut footer) = footer {
            if let Some(extra) = self.footer_classes.as_deref() {
                append_class(&mut footer, extra);
            }
            container.children.push(footer);
        }
        self.render(container)
    }
}

/// A named heading for a sheet or dialog surface.
#[derive(Clone, Debug)]
pub struct SheetTitle {
    name: Cow<'static, str>,
    title: HtmlText,
    utility_classes: Option<Cow<'static, str>>,
}

impl SheetTitle {
    /// Set the heading identity and visible title text.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, title: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            title: title.into(),
            utility_classes: None,
        }
    }

    /// Add caller-owned utility classes to the heading.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Render the `SheetTitle` element with its title text.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut attributes = alloc::vec![("id".into(), self.name.clone().into())];
        if let Some(classes) = self
            .utility_classes
            .as_ref()
            .filter(|classes| !classes.is_empty())
        {
            attributes.push(("class".into(), classes.clone().into()));
        }
        let mut node = Html::view_element("SheetTitle", attributes, false);
        let mut text = Html::new();
        text.text = Some(self.title.clone());
        node.children.push(text);
        node
    }
}

/// Semantic or explicit highlight color for a shimmer sweep.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ShimmerColor {
    /// Theme-aware automatic highlight color.
    #[default]
    Automatic,
    /// Primary theme highlight role.
    Primary,
    /// Success theme highlight role.
    Success,
    /// Explicit RGBA highlight color.
    Custom(u32),
}

/// Highlight half-width across a shimmer label.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ShimmerSpread {
    /// Fraction of the label width.
    Relative(f32),
    /// Fixed half-width in logical pixels.
    Pixels(f32),
}

impl Default for ShimmerSpread {
    fn default() -> Self {
        Self::Relative(0.30)
    }
}

/// Travel direction of a shimmer highlight.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ShimmerDirection {
    /// Travel from start to end.
    #[default]
    Forward,
    /// Travel from end to start.
    Reverse,
}

/// Visual highlight variant for a shimmer sweep.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ShimmerVariant {
    /// Default `gpui-kit` highlight sweep.
    #[default]
    GpuiKit,
    /// Classic linear gradient shimmer highlight (`shimmer-gradient` class).
    ClassicGradient,
}

/// Reusable timing and appearance configuration for one or more shimmer labels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShimmerStyle {
    duration_ms: u32,
    color: ShimmerColor,
    spread: ShimmerSpread,
    direction: ShimmerDirection,
    variant: ShimmerVariant,
    once: bool,
}

impl Default for ShimmerStyle {
    fn default() -> Self {
        Self {
            duration_ms: 2000,
            color: ShimmerColor::Automatic,
            spread: ShimmerSpread::default(),
            direction: ShimmerDirection::Forward,
            variant: ShimmerVariant::GpuiKit,
            once: false,
        }
    }
}

impl ShimmerStyle {
    /// Create the default two-second automatic shimmer style.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the sweep duration in milliseconds.
    #[must_use]
    pub const fn with_duration_ms(mut self, duration_ms: u32) -> Self {
        self.duration_ms = duration_ms;
        self
    }

    /// Set the highlight color role or explicit color.
    #[must_use]
    pub const fn with_color(mut self, color: ShimmerColor) -> Self {
        self.color = color;
        self
    }

    /// Set the relative or pixel half-width of the highlight band.
    #[must_use]
    pub const fn with_spread(mut self, spread: ShimmerSpread) -> Self {
        self.spread = spread;
        self
    }

    /// Set the highlight sweep direction.
    #[must_use]
    pub const fn with_direction(mut self, direction: ShimmerDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Set the visual highlight variant.
    #[must_use]
    pub const fn with_variant(mut self, variant: ShimmerVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Control whether the sweep plays once and stops instead of repeating.
    #[must_use]
    pub const fn with_once(mut self, once: bool) -> Self {
        self.once = once;
        self
    }

    /// Return the configured sweep duration in milliseconds.
    #[must_use]
    pub const fn duration_ms(self) -> u32 {
        self.duration_ms
    }

    /// Return the configured highlight color.
    #[must_use]
    pub const fn color(self) -> ShimmerColor {
        self.color
    }

    /// Return the configured highlight half-width.
    #[must_use]
    pub const fn spread(self) -> ShimmerSpread {
        self.spread
    }

    /// Return the configured sweep direction.
    #[must_use]
    pub const fn direction(self) -> ShimmerDirection {
        self.direction
    }

    /// Return the configured highlight variant.
    #[must_use]
    pub const fn variant(self) -> ShimmerVariant {
        self.variant
    }

    /// Return whether playback stops after one sweep.
    #[must_use]
    pub const fn is_once(self) -> bool {
        self.once
    }
}

/// One running sweep for a named loading status.
#[derive(Clone, Debug)]
pub struct Shimmer {
    name: Cow<'static, str>,
    label: HtmlText,
    running: bool,
    reduce_motion: bool,
    style: ShimmerStyle,
    replay_count: usize,
    utility_classes: Option<Cow<'static, str>>,
}

impl Shimmer {
    /// Define the loading status. Sweeps start on request.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            running: false,
            reduce_motion: false,
            style: ShimmerStyle::default(),
            replay_count: 0,
            utility_classes: None,
        }
    }

    /// Apply a reusable shimmer style configuration.
    #[must_use]
    pub const fn with_style(mut self, style: ShimmerStyle) -> Self {
        self.style = style;
        self
    }

    /// Set the sweep duration in milliseconds.
    #[must_use]
    pub const fn with_duration_ms(mut self, duration_ms: u32) -> Self {
        self.style.duration_ms = duration_ms;
        self
    }

    /// Set the highlight color role or explicit color.
    #[must_use]
    pub const fn with_color(mut self, color: ShimmerColor) -> Self {
        self.style.color = color;
        self
    }

    /// Set the relative or pixel half-width of the highlight band.
    #[must_use]
    pub const fn with_spread(mut self, spread: ShimmerSpread) -> Self {
        self.style.spread = spread;
        self
    }

    /// Set the sweep direction.
    #[must_use]
    pub const fn with_direction(mut self, direction: ShimmerDirection) -> Self {
        self.style.direction = direction;
        self
    }

    /// Set the visual highlight variant (`GpuiKit` or `ClassicGradient`).
    #[must_use]
    pub const fn with_variant(mut self, variant: ShimmerVariant) -> Self {
        self.style.variant = variant;
        self
    }

    /// Configure one-shot playback instead of continuous repetition.
    #[must_use]
    pub const fn with_once(mut self, once: bool) -> Self {
        self.style.once = once;
        self
    }

    /// Set the explicit replay generation for one-shot shimmer playback.
    #[must_use]
    pub const fn with_replay_count(mut self, count: usize) -> Self {
        self.replay_count = count;
        self
    }

    /// Mark whether the sweep is currently active.
    #[must_use]
    pub const fn with_running(mut self, running: bool) -> Self {
        self.running = running && !self.reduce_motion;
        self
    }

    /// Add utility classes to the rendered text node.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Start one sweep if motion is allowed and a sweep is idle.
    pub fn replay(&mut self) -> bool {
        if self.running || self.reduce_motion {
            return false;
        }
        self.running = true;
        true
    }

    /// Increment the replay generation and start one sweep when motion is allowed.
    pub fn restart(&mut self) -> bool {
        if self.reduce_motion {
            self.running = false;
            return false;
        }
        self.replay_count += 1;
        self.running = true;
        true
    }

    /// Mark the current sweep complete.
    pub const fn finish(&mut self) {
        self.running = false;
    }

    /// Apply the current motion preference. Reduced motion stops a sweep.
    pub const fn set_reduced_motion(&mut self, reduce_motion: bool) {
        self.reduce_motion = reduce_motion;
        if reduce_motion {
            self.finish();
        }
    }

    /// Return whether a sweep is active.
    #[must_use]
    pub const fn is_running(&self) -> bool {
        self.running
    }

    /// Return whether reduced motion is enabled.
    #[must_use]
    pub const fn is_reduced_motion(&self) -> bool {
        self.reduce_motion
    }

    /// Return the number of triggered one-shot replays.
    #[must_use]
    pub const fn replay_count(&self) -> usize {
        self.replay_count
    }

    /// Return the configured shimmer style.
    #[must_use]
    pub const fn style(&self) -> ShimmerStyle {
        self.style
    }

    /// Render the status with its current motion, timing, and highlight classes.
    #[must_use]
    pub fn render(&self) -> Html {
        let state_class = if self.running && !self.reduce_motion {
            "shimmer-running"
        } else {
            "shimmer-static"
        };
        let color_class = match self.style.color {
            ShimmerColor::Automatic => "shimmer-color-auto".into(),
            ShimmerColor::Primary => "shimmer-color-primary".into(),
            ShimmerColor::Success => "shimmer-color-success".into(),
            ShimmerColor::Custom(rgba) => format!("shimmer-color-hex-{rgba:08x}"),
        };
        let spread_class = match self.style.spread {
            ShimmerSpread::Relative(ratio) => {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "Relative shimmer spread ratios are normalized in [0, 1]"
                )]
                let thousandths = (ratio.clamp(0.0, 1.0) * 1000.0 + 0.5) as u32;
                format!("shimmer-spread-rel-{thousandths}")
            }
            ShimmerSpread::Pixels(px) => {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "Pixel shimmer spread values are non-negative lengths"
                )]
                let rounded = (px.max(0.0) + 0.5) as u32;
                format!("shimmer-spread-px-{rounded}")
            }
        };
        let direction_class = match self.style.direction {
            ShimmerDirection::Forward => "shimmer-forward",
            ShimmerDirection::Reverse => "shimmer-reverse",
        };
        let duration_class = format!("shimmer-duration-ms-{}", self.style.duration_ms);
        let once_class = if self.style.once {
            format!("shimmer-once shimmer-gen-{}", self.replay_count)
        } else {
            String::new()
        };
        let mut classes = format!(
            "shimmer {state_class} {color_class} {spread_class} {direction_class} {duration_class}"
        );
        if matches!(self.style.variant, ShimmerVariant::ClassicGradient) {
            classes.push_str(" shimmer-gradient");
        }
        if !once_class.is_empty() {
            classes.push(' ');
            classes.push_str(&once_class);
        }
        if let Some(extra) = self.utility_classes.as_deref() {
            if !extra.is_empty() {
                classes.push(' ');
                classes.push_str(extra);
            }
        }
        let mut node = named("Text", self.name.clone(), Some(self.label.clone()));
        node.attributes.push(("class".into(), classes.into()));
        let mut value = Html::new();
        value.text = Some(self.label.clone());
        node.children.push(value);
        node
    }
}

/// Visual shape of a loading skeleton placeholder.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SkeletonVariant {
    /// A rectangular media or content block.
    #[default]
    Rect,
    /// A circular avatar placeholder.
    Circle,
    /// A single-line text bar placeholder.
    Text,
}

impl SkeletonVariant {
    const fn class(self) -> &'static str {
        match self {
            Self::Rect => "skeleton-rect",
            Self::Circle => "skeleton-circle",
            Self::Text => "skeleton-text",
        }
    }
}

/// A named content slot with a loading placeholder.
#[derive(Clone, Debug)]
pub struct Skeleton {
    name: Cow<'static, str>,
    label: HtmlText,
    variant: Option<SkeletonVariant>,
    width: Option<HtmlText>,
    height: Option<HtmlText>,
    pulse: bool,
    utility_classes: Option<Cow<'static, str>>,
}

impl Skeleton {
    /// Define the slot name and its loading announcement.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            variant: None,
            width: None,
            height: None,
            pulse: true,
            utility_classes: None,
        }
    }

    /// Set the placeholder shape variant (`Rect`, `Circle`, or `Text`).
    #[must_use]
    pub const fn with_variant(mut self, variant: SkeletonVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    /// Set explicit width and height attributes for the placeholder.
    #[must_use]
    pub fn with_size(mut self, width: impl Into<HtmlText>, height: impl Into<HtmlText>) -> Self {
        self.width = Some(width.into());
        self.height = Some(height.into());
        self
    }

    /// Set an explicit width attribute for the placeholder.
    #[must_use]
    pub fn with_width(mut self, width: impl Into<HtmlText>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Set an explicit height attribute for the placeholder.
    #[must_use]
    pub fn with_height(mut self, height: impl Into<HtmlText>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// Enable or disable the opacity pulse animation.
    #[must_use]
    pub const fn with_pulse(mut self, pulse: bool) -> Self {
        self.pulse = pulse;
        self
    }

    /// Add utility classes to the placeholder container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    fn is_configured_shape(&self) -> bool {
        self.variant.is_some()
            || self.width.is_some()
            || self.height.is_some()
            || self.utility_classes.is_some()
    }

    /// Use the same slot for a placeholder or ready content.
    #[must_use]
    pub fn render(&self, content: Option<Html>) -> Html {
        match content {
            Some(content) => {
                let mut group = named("Stack", self.name.clone(), None);
                group.children.push(content);
                group
            }
            None if !self.is_configured_shape() => status(
                self.name.clone(),
                self.label.clone(),
                "skeleton",
                self.label.clone(),
            ),
            None => {
                let variant = self.variant.unwrap_or_default();
                let mut classes = String::from("skeleton ");
                classes.push_str(variant.class());
                if self.pulse {
                    classes.push_str(" skeleton-pulse");
                }
                if let Some(extra) = self.utility_classes.as_deref() {
                    if !extra.is_empty() {
                        classes.push(' ');
                        classes.push_str(extra);
                    }
                }
                let mut attributes = vec![
                    ("id".into(), self.name.clone().into()),
                    ("class".into(), classes.into()),
                ];
                if !self.label.is_empty() {
                    attributes.push(("a11y_label".into(), self.label.clone()));
                }
                if let Some(width) = &self.width {
                    attributes.push(("width".into(), width.clone()));
                }
                if let Some(height) = &self.height {
                    attributes.push(("height".into(), height.clone()));
                }
                Html::view_element("Stack", attributes, false)
            }
        }
    }
}

/// Visual size preset or custom pixel side for a spinner.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SpinnerSize {
    /// 12-pixel indicator.
    XSmall,
    /// 14-pixel indicator.
    Small,
    /// 16-pixel default indicator.
    #[default]
    Medium,
    /// 24-pixel indicator.
    Large,
    /// Fixed pixel side length.
    Custom(u16),
}

impl SpinnerSize {
    /// Return the pixel side length for this size.
    #[must_use]
    pub const fn pixels(self) -> u16 {
        match self {
            Self::XSmall => 12,
            Self::Small => 14,
            Self::Medium => 16,
            Self::Large => 24,
            Self::Custom(px) => px,
        }
    }

    const fn class(self) -> &'static str {
        match self {
            Self::XSmall => "spinner-xsmall",
            Self::Small => "spinner-small",
            Self::Medium => "spinner-medium",
            Self::Large => "spinner-large",
            Self::Custom(_) => "spinner-custom",
        }
    }
}

/// Vector glyph used by a spinner.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SpinnerIcon {
    /// Eight radial strokes (`loader.svg`).
    #[default]
    Loader,
    /// Open circular arc (`loader-circle.svg`).
    LoaderCircle,
}

impl SpinnerIcon {
    const fn asset(self) -> &'static str {
        match self {
            Self::Loader => "/explorer-media/loader.svg",
            Self::LoaderCircle => "/explorer-media/loader-circle.svg",
        }
    }

    const fn class(self) -> &'static str {
        match self {
            Self::Loader => "spinner-icon-loader",
            Self::LoaderCircle => "spinner-icon-loader-circle",
        }
    }
}

/// Rotation timing curve for a spinner.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SpinnerEasing {
    /// Smooth acceleration and deceleration (`ease_in_out`).
    #[default]
    EaseInOut,
    /// Constant angular velocity (`linear`).
    Linear,
    /// Forward-and-return bounce (`bounce(ease_in_out)`).
    BounceEaseInOut,
    /// Fast initial turn that settles late (`ease_out_quint`).
    EaseOutQuint,
}

impl SpinnerEasing {
    const fn class(self) -> &'static str {
        match self {
            Self::EaseInOut => "spinner-eased",
            Self::Linear => "spinner-linear",
            Self::BounceEaseInOut => "spinner-bounce",
            Self::EaseOutQuint => "spinner-ease-out-quint",
        }
    }
}

/// A named indeterminate loading status.
#[derive(Clone, Debug)]
pub struct Spinner {
    name: Cow<'static, str>,
    label: HtmlText,
    compact: bool,
    size: Option<SpinnerSize>,
    icon: Option<SpinnerIcon>,
    easing: Option<SpinnerEasing>,
    color_class: Option<Cow<'static, str>>,
    utility_classes: Option<Cow<'static, str>>,
}

impl Spinner {
    /// Define the same readable status across presentation variants.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            compact: false,
            size: None,
            icon: None,
            easing: None,
            color_class: None,
            utility_classes: None,
        }
    }

    /// Choose the smaller presentation.
    #[must_use]
    pub const fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    /// Set the indicator size preset or custom pixel side.
    #[must_use]
    pub const fn with_size(mut self, size: SpinnerSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Choose the vector symbol rendered by the spinner.
    #[must_use]
    pub const fn with_icon(mut self, icon: SpinnerIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Set the rotation timing curve.
    #[must_use]
    pub const fn with_easing(mut self, easing: SpinnerEasing) -> Self {
        self.easing = Some(easing);
        self
    }

    /// Set a theme utility class controlling the spinner ink color.
    #[must_use]
    pub fn with_color_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.color_class = Some(class.into());
        self
    }

    /// Add extra utility classes to the spinner element.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    fn is_rich(&self) -> bool {
        self.size.is_some()
            || self.icon.is_some()
            || self.easing.is_some()
            || self.color_class.is_some()
            || self.utility_classes.is_some()
    }

    /// Render the rotating SVG indicator with explicit size, glyph, color, and easing classes.
    #[must_use]
    pub fn render_indicator(&self) -> Html {
        let size = self.size.unwrap_or(if self.compact {
            SpinnerSize::XSmall
        } else {
            SpinnerSize::Medium
        });
        let icon = self.icon.unwrap_or_default();
        let easing = self.easing.unwrap_or_default();
        let mut classes = format!(
            "icon-tint decorative-icon spinner spinner-ring {} {} {}",
            size.class(),
            icon.class(),
            easing.class(),
        );
        if let Some(color) = self.color_class.as_deref() {
            if !color.is_empty() {
                classes.push(' ');
                classes.push_str(color);
            }
        }
        if let Some(extra) = self.utility_classes.as_deref() {
            if !extra.is_empty() {
                classes.push(' ');
                classes.push_str(extra);
            }
        }
        let mut node = Icon::new(self.name.clone(), self.label.clone())
            .with_utility_classes(classes)
            .render(icon.asset());
        let dimension: HtmlText = alloc::string::ToString::to_string(&size.pixels()).into();
        node.attributes.extend([
            ("width".into(), dimension.clone()),
            ("height".into(), dimension),
        ]);
        node
    }

    /// Render an indeterminate status without an activation action.
    #[must_use]
    pub fn render(&self) -> Html {
        if self.is_rich() {
            return self.render_indicator();
        }
        let classes = if self.compact {
            "spinner spinner-compact"
        } else {
            "spinner spinner-normal"
        };
        status(
            self.name.clone(),
            self.label.clone(),
            classes,
            self.label.clone(),
        )
    }
}

/// Preferred placement of a tooltip relative to its trigger.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TooltipPlacement {
    /// Above the trigger, aligned to the start edge.
    TopLeft,
    /// Above the trigger, centered.
    #[default]
    TopCenter,
    /// Above the trigger, aligned to the end edge.
    TopRight,
    /// Below the trigger, aligned to the start edge.
    BottomLeft,
    /// Below the trigger, centered.
    BottomCenter,
    /// Below the trigger, aligned to the end edge.
    BottomRight,
    /// Left of the trigger, centered vertically.
    LeftCenter,
    /// Right of the trigger, centered vertically.
    RightCenter,
}

impl TooltipPlacement {
    const fn class(self) -> &'static str {
        match self {
            Self::TopLeft => "popup-top-left",
            Self::TopCenter => "popup-top-center",
            Self::TopRight => "popup-top-right",
            Self::BottomLeft => "popup-bottom-left",
            Self::BottomCenter => "popup-bottom-center",
            Self::BottomRight => "popup-bottom-right",
            Self::LeftCenter => "popup-left-center",
            Self::RightCenter => "popup-right-center",
        }
    }
}

/// An optional hint whose lifetime follows a supplied trigger.
#[derive(Clone, Debug)]
pub struct Tooltip {
    name: Cow<'static, str>,
    label: HtmlText,
    visible: bool,
    desktop_trigger: bool,
    placement: Option<TooltipPlacement>,
    delay_ms: Option<u64>,
}

impl Tooltip {
    /// Define the name and text of a supplemental hint.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            visible: false,
            desktop_trigger: false,
            placement: None,
            delay_ms: None,
        }
    }

    /// Enable native desktop pointer and keyboard visibility for the supplied named trigger.
    #[must_use]
    pub const fn with_desktop_trigger(mut self) -> Self {
        self.desktop_trigger = true;
        self
    }

    /// Set the preferred placement relative to the trigger.
    #[must_use]
    pub const fn with_placement(mut self, placement: TooltipPlacement) -> Self {
        self.placement = Some(placement);
        self
    }

    /// Set the show delay in milliseconds for desktop hover triggers.
    #[must_use]
    pub const fn with_delay_ms(mut self, delay_ms: u64) -> Self {
        self.delay_ms = Some(delay_ms);
        self
    }

    /// Request the hint. Return false if it is already visible.
    pub fn show(&mut self) -> bool {
        let changed = !self.visible;
        self.visible = true;
        changed
    }

    /// Hide the hint while keeping its trigger.
    pub const fn hide(&mut self) {
        self.visible = false;
    }

    /// Present a hint only while its trigger remains in the view.
    #[must_use]
    pub fn render(&self, trigger: Option<Html>) -> Html {
        let mut group = Html::view_element("Stack", Vec::new(), false);
        if let Some(trigger) = trigger {
            let name = trigger
                .attributes
                .iter()
                .find_map(|(attribute, value)| {
                    (attribute.name() == Some("id")).then_some(value.as_ref())
                })
                .or_else(|| {
                    trigger.children.first().and_then(|child| {
                        child.attributes.iter().find_map(|(attribute, value)| {
                            (attribute.name() == Some("id")).then_some(value.as_ref())
                        })
                    })
                });
            let local = self.desktop_trigger && name.is_some();
            if self.visible || local {
                let mut hint = status(
                    self.name.clone(),
                    self.label.clone(),
                    "tooltip",
                    self.label.clone(),
                );
                let mut classes = if local {
                    format!("tooltip {DESKTOP_OVERLAY_TRIGGER_CLASS}")
                } else {
                    String::from("tooltip")
                };
                if let Some(name) = name {
                    classes = format!("{classes} popup-anchor-{name}");
                }
                if let Some(placement) = self.placement {
                    classes.push(' ');
                    classes.push_str(placement.class());
                }
                if let Some(delay_ms) = self.delay_ms {
                    classes = format!("{classes} tooltip-delay-{delay_ms}");
                }
                if let Some((_, current)) = hint
                    .attributes
                    .iter_mut()
                    .find(|(attribute, _)| attribute.name() == Some("class"))
                {
                    *current = classes.into();
                }
                group.children.push(trigger);
                group.children.push(hint);
            } else {
                group.children.push(trigger);
            }
        }

        group
    }
}
