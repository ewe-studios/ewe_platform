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
        Html::view_element("Toggle", attributes, self.attach_state && state.enabled)
    }
}

fn boolean_property(value: bool) -> &'static str {
    if value {
        "true"
    } else {
        "false"
    }
}
