use alloc::{borrow::Cow, vec};

use foundation_ui_traits::{Html, HtmlText};

use crate::shared::ui_base::SwitchState;

/// The size of the switch track. The two compact sizes use the same track.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SwitchSize {
    XSmall,
    Small,
    #[default]
    Medium,
    Large,
}

/// The meaning of the active track color.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SwitchColor {
    #[default]
    Primary,
    Success,
    Destructive,
    /// Neutral monochrome track for settings and quiet surfaces.
    Neutral,
}

/// Placement of an external visible label beside the switch track.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SwitchLabelPlacement {
    /// Render only the switch control with no external label wrapper.
    #[default]
    None,
    /// Render a horizontal row with the text label before the switch.
    Leading,
    /// Render a horizontal row with the switch before the text label.
    Trailing,
}

impl SwitchLabelPlacement {
    /// Choose leading label order on web surfaces and trailing order on native surfaces.
    #[must_use]
    pub const fn for_web(web: bool) -> Self {
        if web {
            Self::Leading
        } else {
            Self::Trailing
        }
    }
}

/// A named on or off control for a Foundation application view.
/// The application owns its settings. The host reports the requested value.
///
/// ```
/// use foundation_ui::{components::Switch, shared::ui_base::SwitchState};
///
/// let accessibility_label = "Product updates";
/// let control = Switch::new("product-updates", accessibility_label, "host:product_updates");
/// let mut state = SwitchState { checked: false, enabled: true };
/// let initial_view = control.render(state);
/// assert!(state.request(true));
/// let updated_view = control.render(state);
/// assert_ne!(initial_view, updated_view);
/// ```
#[derive(Clone, Debug)]
pub struct Switch {
    name: Cow<'static, str>,
    accessibility_label: HtmlText,
    action: Cow<'static, str>,
    attach_state: bool,
    size: Option<SwitchSize>,
    color: SwitchColor,
    hide_label: bool,
    label_placement: SwitchLabelPlacement,
    label_classes: Option<Cow<'static, str>>,
    label_spacing: Option<Cow<'static, str>>,
}

impl Switch {
    /// Define a stable element name, accessible label and registered change action.
    /// Use the same name in the initial view and later named updates.
    /// The action reference starts with `host:` or `server:`.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        accessibility_label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            accessibility_label: accessibility_label.into(),
            action: action.into(),
            attach_state: false,
            size: None,
            color: SwitchColor::Primary,
            hide_label: false,
            label_placement: SwitchLabelPlacement::None,
            label_classes: None,
            label_spacing: None,
        }
    }

    /// Set the track size independently of the label.
    #[must_use]
    pub fn with_size(mut self, size: SwitchSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Choose the color of the active track.
    #[must_use]
    pub fn with_color(mut self, color: SwitchColor) -> Self {
        self.color = color;
        self
    }

    /// Hide the visible label and keep the accessible name.
    #[must_use]
    pub fn without_label(mut self) -> Self {
        self.hide_label = true;
        self
    }

    /// Place a visible text label before or after the switch control.
    #[must_use]
    pub const fn with_label_placement(mut self, placement: SwitchLabelPlacement) -> Self {
        self.label_placement = placement;
        self
    }

    /// Apply utility classes to the external label when label placement is active.
    #[must_use]
    pub fn with_label_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.label_classes = Some(classes.into());
        self
    }

    /// Override the spacing between the switch control and its external label.
    #[must_use]
    pub fn with_label_spacing(mut self, spacing: impl Into<Cow<'static, str>>) -> Self {
        self.label_spacing = Some(spacing.into());
        self
    }

    /// Send the signed state of this view with each accepted change.
    #[must_use]
    pub fn with_action_state(mut self) -> Self {
        self.attach_state = true;
        self
    }

    /// Render the committed value for the selected host.
    /// A locked switch has no change binding.
    #[must_use]
    pub fn render(&self, state: SwitchState) -> Html {
        let mut attributes = vec![
            ("id".into(), self.name.clone().into()),
            ("a11y_label".into(), self.accessibility_label.clone()),
            ("checked".into(), boolean_property(state.checked).into()),
            ("enabled".into(), boolean_property(state.enabled).into()),
        ];
        let size = match self.size {
            None => "",
            Some(SwitchSize::XSmall) => "switch-xsmall",
            Some(SwitchSize::Small) => "switch-small",
            Some(SwitchSize::Medium) => "switch-medium",
            Some(SwitchSize::Large) => "switch-large",
        };
        let color = match self.color {
            SwitchColor::Primary => "",
            SwitchColor::Success => "switch-success",
            SwitchColor::Destructive => "switch-destructive",
            SwitchColor::Neutral => "switch-neutral",
        };
        let label = if self.hide_label { "switch-bare" } else { "" };
        if self.size.is_some() || self.color != SwitchColor::Primary || self.hide_label {
            let classes = [size, color, label]
                .into_iter()
                .filter(|class| !class.is_empty())
                .collect::<alloc::vec::Vec<_>>()
                .join(" ");
            attributes.push(("class".into(), classes.into()));
        }
        if state.enabled {
            attributes.push(("ewe:on:change".into(), self.action.clone().into()));
        }
        let toggle = Html::view_element("Toggle", attributes, self.attach_state && state.enabled);
        match self.label_placement {
            SwitchLabelPlacement::None => toggle,
            SwitchLabelPlacement::Leading | SwitchLabelPlacement::Trailing => {
                let default_spacing = if self.label_placement == SwitchLabelPlacement::Leading {
                    "10"
                } else {
                    "8"
                };
                let spacing = self
                    .label_spacing
                    .clone()
                    .unwrap_or(Cow::Borrowed(default_spacing));
                let mut text_attrs = alloc::vec::Vec::new();
                if let Some(classes) = self
                    .label_classes
                    .as_ref()
                    .filter(|classes| !classes.is_empty())
                {
                    text_attrs.push(("class".into(), classes.clone().into()));
                }
                let mut text = Html::view_element("Text", text_attrs, false);
                text.children.push(Html {
                    text: Some(self.accessibility_label.clone()),
                    ..Html::new()
                });
                let mut row = Html::view_element(
                    "Stack",
                    vec![
                        ("axis".into(), "horizontal".into()),
                        ("align".into(), "center".into()),
                        ("spacing".into(), spacing.into()),
                    ],
                    false,
                );
                if self.label_placement == SwitchLabelPlacement::Leading {
                    row.children.extend([text, toggle]);
                } else {
                    row.children.extend([toggle, text]);
                }
                row
            }
        }
    }
}

fn boolean_property(value: bool) -> &'static str {
    if value {
        "true"
    } else {
        "false"
    }
}
