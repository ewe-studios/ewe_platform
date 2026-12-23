//! Named overlays and feedback for application views.

use alloc::{borrow::Cow, format, string::String, vec::Vec};

use foundation_ui_traits::{Html, HtmlText};

use super::{
    collections::{named, text},
    Button, Dialog,
};

fn with_class(mut node: Html, classes: impl Into<HtmlText>) -> Html {
    node.attributes.push(("class".into(), classes.into()));
    node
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
    /// A condition that may need attention.
    Warning,
    /// A failure that needs attention.
    Error,
}

impl Severity {
    const fn classes(self) -> &'static str {
        match self {
            Self::Information => "alert alert-information",
            Self::Warning => "alert alert-warning",
            Self::Error => "alert alert-error",
        }
    }
}

/// A named inline alert with an optional dismiss command.
#[derive(Clone, Debug)]
pub struct Alert {
    name: Cow<'static, str>,
    severity: Severity,
    label: HtmlText,
    dismiss: Option<Button>,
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
            dismiss: None,
        }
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

    /// Render the message and its optional command.
    #[must_use]
    pub fn render(&self) -> Html {
        let group = named("Stack", self.name.clone(), Some(self.label.clone()));
        let mut group = with_class(group, self.severity.classes());
        group.children.push(text(self.label.clone()));
        if let Some(button) = &self.dismiss {
            group.children.push(button.render(true));
        }
        group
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

/// Application-owned open state for a named urgent decision.
#[derive(Clone, Debug)]
pub struct AlertDialog {
    surface: Dialog,
    open: bool,
}

impl AlertDialog {
    /// Define the alert's name and accessible title.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            surface: Dialog::new(name, label),
            open: false,
        }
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
        self.open
            .then(|| with_class(self.surface.render(content), "alert-dialog"))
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

/// A named nonmodal surface with application-owned visibility.
#[derive(Clone, Debug)]
pub struct Popover(Popup);

impl Popover {
    /// Define the surface name and the label for its supporting content.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self(Popup::new(name, label))
    }

    /// Attach this surface to a named trigger on hosts that support anchored overlays.
    #[must_use]
    pub fn with_anchor(mut self, trigger: impl Into<Cow<'static, str>>) -> Self {
        self.0.anchor = Some(trigger.into());
        self
    }

    /// Show this popover.
    pub fn open(&mut self) -> bool {
        self.0.update(true)
    }

    /// Close this popover.
    pub fn dismiss(&mut self) -> bool {
        self.0.update(false)
    }

    /// Present the supplied form or informational content while open.
    #[must_use]
    pub fn render(&self, content: Html) -> Option<Html> {
        self.0.render("Stack", "popover", content)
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
}

impl Progress {
    /// Start with an unknown total and no reported progress.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            percent: None,
            cancelled: false,
        }
    }

    /// Set the initial measured progress.
    #[must_use]
    pub fn with_value(mut self, value: u64, total: u64) -> Self {
        self.update(value, total);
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
