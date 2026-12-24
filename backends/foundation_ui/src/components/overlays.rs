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

    const fn icon_spec(self) -> (&'static str, u32) {
        match self {
            Self::Information => ("Info", 0x1684_B5FF),
            Self::Success => ("CircleCheck", 0x16A3_4AFF),
            Self::Warning => ("TriangleAlert", 0xCC87_14FF),
            Self::Error => ("CircleX", 0xDC26_26FF),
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
        let (label, default_color) = self.severity.icon_spec();
        let color = self.icon_color.unwrap_or(default_color);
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
        Icon::new(format!("{}-icon", self.name), label).render_inline(vec![DrawingMark {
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

#[derive(Clone, Debug)]
struct Popup {
    anchor: Option<Cow<'static, str>>,
    name: Cow<'static, str>,
    label: HtmlText,
    open: bool,
    desktop_trigger: bool,
}

impl Popup {
    fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            anchor: None,
            name: name.into(),
            label: label.into(),
            open: false,
            desktop_trigger: false,
        }
    }

    fn update(&mut self, open: bool) -> bool {
        let changed = open != self.open;
        self.open = open;
        changed
    }

    fn render(&self, kind: &'static str, classes: &'static str, content: Html) -> Option<Html> {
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
            view.children.push(content);
            view
        })
    }
}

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
}

impl HoverCard {
    /// Define the name and accessible label of a supporting card.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            surface: Popup::new(name, label),
            in_trigger: false,
            in_content: false,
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
        self.surface.render("Stack", "hover-card", content)
    }
}

/// A named collection of active notifications keyed by event.
#[derive(Clone, Debug)]
pub struct Notification {
    name: Cow<'static, str>,
    active: Vec<(String, HtmlText)>,
}

impl Notification {
    /// Create an empty named notification group.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>) -> Self {
        Self {
            name: name.into(),
            active: Vec::new(),
        }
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

    /// Remove the current notification for this event.
    pub fn dismiss(&mut self, key: &str) -> bool {
        let previous = self.active.len();
        self.active.retain(|(active, _)| active != key);
        previous != self.active.len()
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
}

/// Preferred placement of a popover relative to its trigger.
pub type PopoverPlacement = TooltipPlacement;

/// A named nonmodal surface with application-owned visibility.
#[derive(Clone, Debug)]
pub struct Popover {
    surface: Popup,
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
            surface: Popup::new(name, label),
            placement: None,
            arrow: false,
            arrow_id: None,
            utility_classes: None,
        }
    }

    /// Attach this surface to a named trigger on hosts that support anchored overlays.
    #[must_use]
    pub fn with_anchor(mut self, trigger: impl Into<Cow<'static, str>>) -> Self {
        self.surface.anchor = Some(trigger.into());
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

    /// Add utility classes to the popover container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Show this popover.
    pub fn open(&mut self) -> bool {
        self.surface.update(true)
    }

    /// Close this popover.
    pub fn dismiss(&mut self) -> bool {
        self.surface.update(false)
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
            .unwrap_or_else(|| format!("{}-tip", self.surface.name).into());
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
        let mut view = self.surface.render("Stack", "popover", content)?;
        if let Some(placement) = self.placement {
            append_class(&mut view, placement.class());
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
    track_color: u32,
    fill_color: u32,
}

impl Progress {
    const DEFAULT_TRACK_COLOR: u32 = 0xA5B3_C4FF;
    const DEFAULT_FILL_COLOR: u32 = 0x426E_CEFF;

    /// Start with an unknown total and no reported progress.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            percent: None,
            cancelled: false,
            track_color: Self::DEFAULT_TRACK_COLOR,
            fill_color: Self::DEFAULT_FILL_COLOR,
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
        self.track_color = track_color;
        self.fill_color = fill_color;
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
        let mut marks = vec![mark("track", self.track_color, 100)];
        if percent > 0 {
            marks.push(mark("fill", self.fill_color, percent));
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
        Html::view_element(
            "DrawingSurface",
            vec![
                ("id".into(), name.into().into()),
                ("class".into(), "icon".into()),
                ("width".into(), width.into()),
                ("height".into(), height.into()),
                ("drawing".into(), drawing.to_attribute().into()),
            ],
            false,
        )
    }
}

/// The logical edge from which a sheet opens.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SheetEdge {
    /// The start edge in the reading direction.
    Start,
    /// The end edge in the reading direction.
    End,
    /// The bottom edge of the surface.
    Bottom,
}

/// A sheet with an independent application-owned open state.
#[derive(Clone, Debug)]
pub struct Sheet {
    surface: Popup,
    edge: SheetEdge,
}

impl Sheet {
    /// Define the name, accessible title, and logical edge.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        edge: SheetEdge,
    ) -> Self {
        Self {
            surface: Popup::new(name, label),
            edge,
        }
    }

    /// Mark the sheet visible.
    pub fn open(&mut self) -> bool {
        self.surface.update(true)
    }

    /// Mark the sheet hidden.
    pub fn dismiss(&mut self) -> bool {
        self.surface.update(false)
    }

    /// Render the active sheet with caller-provided content.
    #[must_use]
    pub fn render(&self, content: Html) -> Option<Html> {
        let classes = match self.edge {
            SheetEdge::Start => "sheet sheet-start",
            SheetEdge::End => "sheet sheet-end",
            SheetEdge::Bottom => "sheet sheet-bottom",
        };
        self.surface.render("Modal", classes, content)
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

/// One running sweep for a named loading status.
#[derive(Clone, Debug)]
pub struct Shimmer {
    name: Cow<'static, str>,
    label: HtmlText,
    running: bool,
    reduce_motion: bool,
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
        }
    }

    /// Start one sweep if motion is allowed and a sweep is idle.
    pub fn replay(&mut self) -> bool {
        if self.running || self.reduce_motion {
            return false;
        }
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

    /// Render the status with its current motion class.
    #[must_use]
    pub fn render(&self) -> Html {
        let classes = if self.running {
            "shimmer shimmer-running"
        } else {
            "shimmer shimmer-static"
        };
        status(
            self.name.clone(),
            self.label.clone(),
            classes,
            self.label.clone(),
        )
    }
}

/// A named content slot with a loading placeholder.
#[derive(Clone, Debug)]
pub struct Skeleton {
    name: Cow<'static, str>,
    label: HtmlText,
}

impl Skeleton {
    /// Define the slot name and its loading announcement.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
        }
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
            None => status(
                self.name.clone(),
                self.label.clone(),
                "skeleton",
                self.label.clone(),
            ),
        }
    }
}

/// A named indeterminate loading status.
#[derive(Clone, Debug)]
pub struct Spinner {
    name: Cow<'static, str>,
    label: HtmlText,
    compact: bool,
}

impl Spinner {
    /// Define the same readable status across presentation variants.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            compact: false,
        }
    }

    /// Choose the smaller presentation.
    #[must_use]
    pub const fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    /// Render an indeterminate status without an activation action.
    #[must_use]
    pub fn render(&self) -> Html {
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
            let name = trigger.attributes.iter().find_map(|(attribute, value)| {
                (attribute.name() == Some("id")).then_some(value.as_ref())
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
