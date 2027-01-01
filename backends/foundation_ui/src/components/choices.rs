//! Named controls for committing an application choice.

use alloc::{
    borrow::Cow,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use foundation_ui_traits::{Html, HtmlText};

use super::visuals::Icon;
use crate::shared::ui_base::RADIO_GROUP_CLASS;

/// Set the indicator and label size for a radio option.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RadioSize {
    XSmall,
    Small,
    #[default]
    Medium,
    Large,
}

/// One radio option with a stable application value.
#[derive(Clone, Debug)]
pub struct Radio {
    name: Cow<'static, str>,
    label: HtmlText,
    value: HtmlText,
    action: Cow<'static, str>,
    attach_state: bool,
    size: Option<RadioSize>,
    description: Option<HtmlText>,
    utility_classes: Option<Cow<'static, str>>,
    property_updates: bool,
}

impl Radio {
    /// Set the option name, accessible label, value and selection action.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        value: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            value: value.into(),
            action: action.into(),
            attach_state: false,
            size: None,
            description: None,
            utility_classes: None,
            property_updates: false,
        }
    }

    /// Set the indicator and label size. Omit this to keep the host default.
    #[must_use]
    pub fn with_size(mut self, size: RadioSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Show details below the label and expose them to assistive technology.
    #[must_use]
    pub fn with_description(mut self, description: impl Into<HtmlText>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Add caller-owned utility classes to the rendered radio control.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Keep the tap binding when the host updates only the checked property.
    /// Use this on hosts that suppress taps while the option is checked.
    #[must_use]
    pub fn with_property_updates(mut self) -> Self {
        self.property_updates = true;
        self
    }

    /// Attach the receiving view state to selection requests.
    #[must_use]
    pub fn with_action_state(mut self) -> Self {
        self.attach_state = true;
        self
    }

    /// Expose the committed selection and offer an action for an enabled new choice.
    #[must_use]
    pub fn render(&self, selected: bool, enabled: bool) -> Html {
        let bind_selection = enabled && (!selected || self.property_updates);
        let mut attributes = vec![
            ("id".into(), self.name.clone().into()),
            ("a11y_label".into(), self.label.clone()),
            ("value".into(), self.value.clone()),
            (
                "checked".into(),
                if selected { "true" } else { "false" }.into(),
            ),
            (
                "enabled".into(),
                if enabled { "true" } else { "false" }.into(),
            ),
        ];
        if bind_selection {
            attributes.push(("ewe:on:tap".into(), self.action.clone().into()));
        }
        let mut classes = Vec::new();
        if let Some(size) = self.size {
            let class = match size {
                RadioSize::XSmall => "radio-size-xsmall",
                RadioSize::Small => "radio-size-small",
                RadioSize::Medium => "radio-size-medium",
                RadioSize::Large => "radio-size-large",
            };
            classes.push(class);
        }
        if let Some(extra) = self
            .utility_classes
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            classes.push(extra);
        }
        if !classes.is_empty() {
            attributes.push(("class".into(), classes.join(" ").into()));
        }
        let mut option =
            Html::view_element("Radio", attributes, self.attach_state && bind_selection);
        if let Some(description) = &self.description {
            let mut details = Html::view_element(
                "Text",
                vec![("id".into(), format!("{}-description", self.name).into())],
                false,
            );
            let mut text = Html::new();
            text.text = Some(description.clone());
            details.children.push(text);
            option.children.push(details);
        }
        option
    }
}

/// Set the size for a toggle command. Medium keeps the default host size.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ToggleSize {
    /// The smallest toggle size.
    XSmall,
    /// One step below medium.
    Small,
    /// The default toggle size.
    #[default]
    Medium,
    /// One step above medium.
    Large,
}

impl ToggleSize {
    const fn class(self) -> &'static str {
        match self {
            Self::XSmall => "toggle-xsmall",
            Self::Small => "toggle-small",
            Self::Medium => "toggle-medium",
            Self::Large => "toggle-large",
        }
    }
}

/// Set the visual treatment for a toggle command.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ToggleVariant {
    /// The standard toggle appearance.
    #[default]
    Default,
    /// A minimal toggle with no resting border.
    Ghost,
    /// A toggle with an explicit border outline.
    Outline,
}

impl ToggleVariant {
    const fn class(self) -> &'static str {
        match self {
            Self::Default => "toggle-default",
            Self::Ghost => "toggle-ghost",
            Self::Outline => "toggle-outline",
        }
    }
}

#[derive(Clone, Debug)]
struct ToggleIcon {
    asset: HtmlText,
    utility_classes: Option<Cow<'static, str>>,
    size: Option<u16>,
}

/// A command with a persistent pressed state.
#[derive(Clone, Debug)]
pub struct Toggle {
    name: Cow<'static, str>,
    label: HtmlText,
    text: Option<HtmlText>,
    icon: Option<ToggleIcon>,
    action: Cow<'static, str>,
    size: Option<ToggleSize>,
    variant: Option<ToggleVariant>,
    utility_classes: Option<Cow<'static, str>>,
    attach_state: bool,
}

impl Toggle {
    /// Set the command identity and its change action.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            text: None,
            icon: None,
            action: action.into(),
            size: None,
            variant: None,
            utility_classes: None,
            attach_state: false,
        }
    }

    /// Set the visible text separately from the accessible name.
    #[must_use]
    pub fn with_text(mut self, text: impl Into<HtmlText>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Show a Scalable Vector Graphics (SVG) icon inside the toggle button.
    #[must_use]
    pub fn with_icon(mut self, asset: impl Into<HtmlText>) -> Self {
        let icon = self.icon.get_or_insert_with(|| ToggleIcon {
            asset: "".into(),
            utility_classes: None,
            size: None,
        });
        icon.asset = asset.into();
        self
    }

    /// Append utility classes to the toggle icon.
    #[must_use]
    pub fn with_icon_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        if let Some(icon) = &mut self.icon {
            icon.utility_classes = Some(classes.into());
        }
        self
    }

    /// Set the icon width and height in pixels.
    #[must_use]
    pub const fn with_icon_size(mut self, size: u16) -> Self {
        if let Some(icon) = &mut self.icon {
            icon.size = Some(size);
        }
        self
    }

    /// Set the toggle size without changing its label or pressed state.
    #[must_use]
    pub const fn with_size(mut self, size: ToggleSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Set the toggle visual treatment.
    #[must_use]
    pub const fn with_variant(mut self, variant: ToggleVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    /// Append caller-owned utility classes after the toggle classes.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Attach the receiving view state to toggle requests.
    #[must_use]
    pub fn with_action_state(mut self) -> Self {
        self.attach_state = true;
        self
    }

    /// Expose the current pressed value and the action that requests its inverse.
    #[must_use]
    pub fn render(&self, pressed: bool, enabled: bool) -> Html {
        let mut props = vec![
            ("id".into(), self.name.clone().into()),
            ("a11y_label".into(), self.label.clone()),
            (
                "checked".into(),
                if pressed { "true" } else { "false" }.into(),
            ),
            (
                "enabled".into(),
                if enabled { "true" } else { "false" }.into(),
            ),
        ];
        let mut classes = Vec::new();
        if let Some(size) = self.size {
            classes.push(size.class());
        }
        if let Some(variant) = self.variant {
            classes.push(variant.class());
        }
        if let Some(extra) = self
            .utility_classes
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            classes.push(extra);
        }
        if !classes.is_empty() {
            props.push(("class".into(), classes.join(" ").into()));
        }
        if enabled {
            props.push(("ewe:on:change".into(), self.action.clone().into()));
        }
        let mut control = Html::view_element("ToggleButton", props, self.attach_state && enabled);
        if let Some(icon) = &self.icon {
            let icon_classes = match icon.utility_classes.as_deref() {
                Some(extra) if !extra.is_empty() => {
                    format!("icon-tint decorative-icon toggle-icon {extra}")
                }
                _ => "icon-tint decorative-icon toggle-icon".to_string(),
            };
            let side = icon.size.unwrap_or(match self.size {
                Some(ToggleSize::XSmall) => 12,
                Some(ToggleSize::Small) => 14,
                Some(ToggleSize::Medium) | None => 16,
                Some(ToggleSize::Large) => 18,
            });
            let side_text = side.to_string();
            let mut glyph = Icon::new(format!("{}-icon", self.name), "")
                .with_utility_classes(icon_classes)
                .render(icon.asset.clone());
            glyph
                .attributes
                .push(("width".into(), side_text.clone().into()));
            glyph.attributes.push(("height".into(), side_text.into()));
            control.children.push(glyph);
        }
        if let Some(text) = &self.text {
            let mut child = Html::new();
            child.text = Some(text.clone());
            control.children.push(child);
        }
        control
    }
}

#[derive(Clone, Debug)]
struct StarIconStyle {
    filled_asset: HtmlText,
    empty_asset: HtmlText,
    tone_class: Cow<'static, str>,
    outline_class: Cow<'static, str>,
    size: u16,
}

/// A rating with one selectable option for each configured value.
#[derive(Clone, Debug)]
pub struct Rating {
    name: Cow<'static, str>,
    label: HtmlText,
    options: Vec<Radio>,
    spacing: Option<u16>,
    cumulative: bool,
    star_icons: Option<StarIconStyle>,
}

impl Rating {
    /// Set readable option labels in increasing value order, starting at one.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
        option_labels: impl IntoIterator<Item = HtmlText>,
    ) -> Self {
        let name = name.into();
        let action = action.into();
        let options = option_labels
            .into_iter()
            .enumerate()
            .map(|(index, option)| {
                let value = index + 1;
                Radio::new(
                    format!("{name}-{value}"),
                    option,
                    value.to_string(),
                    action.clone(),
                )
            })
            .collect();
        Self {
            name,
            label: label.into(),
            options,
            spacing: None,
            cumulative: false,
            star_icons: None,
        }
    }

    /// Set horizontal spacing between rating options.
    #[must_use]
    pub const fn with_spacing(mut self, spacing: u16) -> Self {
        self.spacing = Some(spacing);
        self
    }

    /// Use each option identifier as its submitted radio value.
    #[must_use]
    pub fn with_id_values(mut self) -> Self {
        for option in &mut self.options {
            option.value = option.name.clone().into();
        }
        self
    }

    /// Keep tap bindings on checked options when the host updates checked state directly.
    #[must_use]
    pub fn with_property_updates(mut self) -> Self {
        for option in &mut self.options {
            option.property_updates = true;
        }
        self
    }

    /// Attach receiving view state to rating selection requests.
    #[must_use]
    pub fn with_action_state(mut self) -> Self {
        for option in &mut self.options {
            option.attach_state = true;
        }
        self
    }

    /// Mark every option up to the current value as checked.
    #[must_use]
    pub const fn with_cumulative_selection(mut self) -> Self {
        self.cumulative = true;
        self
    }

    /// Render each option with a filled or empty star icon at the given pixel size.
    #[must_use]
    pub fn with_star_icons(
        mut self,
        filled_asset: impl Into<HtmlText>,
        empty_asset: impl Into<HtmlText>,
        tone_class: impl Into<Cow<'static, str>>,
        outline_class: impl Into<Cow<'static, str>>,
        size: u16,
    ) -> Self {
        self.star_icons = Some(StarIconStyle {
            filled_asset: filled_asset.into(),
            empty_asset: empty_asset.into(),
            tone_class: tone_class.into(),
            outline_class: outline_class.into(),
            size,
        });
        self
    }

    /// Show the current rating. Zero represents an unselected rating.
    #[must_use]
    pub fn render(&self, value: usize, enabled: bool) -> Html {
        let mut group = choice_group(self.name.clone(), &self.label, false);
        if let Some(spacing) = self.spacing {
            set_attribute(&mut group, "spacing", spacing.to_string().into());
        }
        group
            .children
            .extend(self.options.iter().enumerate().map(|(index, option)| {
                let selected = if self.cumulative {
                    index < value
                } else {
                    index + 1 == value
                };
                let mut item = option.render(selected, enabled);
                if let Some(style) = &self.star_icons {
                    let filled = index < value;
                    let (asset, icon_class) = if filled {
                        (&style.filled_asset, style.tone_class.as_ref())
                    } else {
                        (&style.empty_asset, style.outline_class.as_ref())
                    };
                    item.attributes.push((
                        "class".into(),
                        format!("rating-star {}", style.tone_class).into(),
                    ));
                    let mut icon = Icon::new(format!("{}-icon", option.name), "")
                        .with_utility_classes(format!("icon-tint {icon_class}"))
                        .render(asset.clone());
                    let side = style.size.to_string();
                    let icon_side = style.size.saturating_sub(4).to_string();
                    for attr in ["height", "width"] {
                        item.attributes.push((attr.into(), side.clone().into()));
                        icon.attributes
                            .push((attr.into(), icon_side.clone().into()));
                    }
                    item.children.push(icon);
                }
                item
            }));
        group
    }

    /// Render the rating with caller-supplied custom icon elements for each option.
    #[must_use]
    pub fn render_with_icons(
        &self,
        value: usize,
        enabled: bool,
        mut icon_for: impl FnMut(usize, bool) -> Html,
    ) -> Html {
        let mut group = choice_group(self.name.clone(), &self.label, false);
        if let Some(spacing) = self.spacing {
            set_attribute(&mut group, "spacing", spacing.to_string().into());
        }
        group
            .children
            .extend(self.options.iter().enumerate().map(|(index, option)| {
                let filled = index < value;
                let selected = if self.cumulative {
                    filled
                } else {
                    index + 1 == value
                };
                let mut item = option.render(selected, enabled);
                item.children.push(icon_for(index, filled));
                item
            }));
        group
    }
}

/// A named action that can become the current step.
#[derive(Clone, Debug)]
pub struct Step {
    name: Cow<'static, str>,
    label: HtmlText,
    enabled: bool,
    description: Option<HtmlText>,
    icon: Option<HtmlText>,
}

impl Step {
    /// Set the step name, label and availability.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        enabled: bool,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            enabled,
            description: None,
            icon: None,
        }
    }

    /// Show details below the step label.
    #[must_use]
    pub fn with_description(mut self, description: impl Into<HtmlText>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Show a themed vector icon inside the circular step indicator.
    #[must_use]
    pub fn with_icon(mut self, icon: impl Into<HtmlText>) -> Self {
        self.icon = Some(icon.into());
        self
    }
}

/// A named sequence that keeps the current step when its layout changes.
#[derive(Clone, Debug)]
pub struct Stepper {
    name: Cow<'static, str>,
    label: HtmlText,
    action: Cow<'static, str>,
    steps: Vec<Step>,
    size: Option<RadioSize>,
    text_center: bool,
    attach_state: bool,
    utility_classes: Option<Cow<'static, str>>,
    mobile: bool,
}

impl Stepper {
    /// Define the sequence and the action that receives the named step.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
        steps: Vec<Step>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            action: action.into(),
            steps,
            size: None,
            text_center: false,
            attach_state: false,
            utility_classes: None,
            mobile: false,
        }
    }

    /// Set the indicator and label size for every step.
    #[must_use]
    pub const fn with_size(mut self, size: RadioSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Center each step indicator and its labels horizontally.
    #[must_use]
    pub const fn with_text_center(mut self, center: bool) -> Self {
        self.text_center = center;
        self
    }

    /// Attach signed view state to step selection actions.
    #[must_use]
    pub const fn with_action_state(mut self) -> Self {
        self.attach_state = true;
        self
    }

    /// Append caller-owned utility classes to the stepper container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Render horizontal steppers vertically on narrow mobile viewports.
    #[must_use]
    pub const fn with_mobile_layout(mut self, mobile: bool) -> Self {
        self.mobile = mobile;
        self
    }

    /// Keep the current step selected in either layout axis.
    #[must_use]
    pub fn render(&self, current: &str, vertical: bool) -> Html {
        let vertical = vertical || self.mobile;
        let mut group = choice_group(self.name.clone(), &self.label, vertical);
        if let Some(extra) = self
            .utility_classes
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            set_attribute(
                &mut group,
                "class",
                format!("{RADIO_GROUP_CLASS} {extra}").into(),
            );
        }
        group.children.extend(self.steps.iter().map(|step| {
            let mut radio = Radio::new(
                step.name.clone(),
                step.label.clone(),
                step.name.clone(),
                self.action.clone(),
            );
            if let Some(size) = self.size {
                radio = radio.with_size(size);
            }
            if let Some(description) = &step.description {
                radio = radio.with_description(description.clone());
            }
            radio.render(step.name == current, step.enabled)
        }));
        group
    }

    /// Render numbered or icon circular steps with connecting progress lines.
    #[allow(clippy::too_many_lines)]
    #[must_use]
    pub fn render_steps(&self, current: &str, vertical: bool) -> Html {
        let vertical = vertical || self.mobile;
        let size = self.size.unwrap_or(RadioSize::Medium);
        let size_suffix = match size {
            RadioSize::XSmall => "xs",
            RadioSize::Small => "sm",
            RadioSize::Medium => "md",
            RadioSize::Large => "lg",
        };
        let icon_px = match size {
            RadioSize::XSmall => "8",
            RadioSize::Small => "12",
            RadioSize::Medium => "14",
            RadioSize::Large => "16",
        };
        let current_index = self
            .steps
            .iter()
            .position(|step| step.name == current)
            .unwrap_or(0);
        let total = self.steps.len();
        let centered = self.text_center && !vertical;

        let mut root_classes = format!(
            "stepper stepper-{size_suffix} {}",
            if vertical {
                "stepper-vertical"
            } else {
                "stepper-horizontal"
            }
        );
        if centered {
            root_classes.push_str(" stepper-centered");
        }
        if let Some(extra) = self
            .utility_classes
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            root_classes.push(' ');
            root_classes.push_str(extra);
        }

        let root_spacing = if vertical || centered { "0" } else { "4" };
        let mut group = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("a11y_label".into(), self.label.clone()),
                ("class".into(), root_classes.into()),
                (
                    "axis".into(),
                    if vertical { "vertical" } else { "horizontal" }.into(),
                ),
                ("align".into(), "start".into()),
                ("spacing".into(), root_spacing.into()),
            ],
            false,
        );

        for (index, step) in self.steps.iter().enumerate() {
            let is_first = index == 0;
            let is_last = index + 1 == total;
            let is_checked = index <= current_index;
            let is_passed = index < current_index;
            let left_passed = index <= current_index;

            // Build the circular step indicator with its number or themed vector icon.
            let mut circle_class = format!("stepper-circle stepper-circle-{size_suffix}");
            if is_checked {
                circle_class.push_str(" stepper-circle-active");
            } else if step.enabled {
                circle_class.push_str(" stepper-circle-enabled");
            }
            if !step.enabled {
                circle_class.push_str(" stepper-circle-disabled");
            }

            let mut circle = Html::view_element(
                "Stack",
                vec![
                    ("id".into(), format!("{}-circle", step.name).into()),
                    ("class".into(), circle_class.into()),
                    ("align".into(), "center".into()),
                ],
                false,
            );
            if size != RadioSize::XSmall {
                if let Some(icon_asset) = &step.icon {
                    let icon_class = if is_checked {
                        "icon-tint stepper-icon stepper-icon-active"
                    } else {
                        "icon-tint stepper-icon"
                    };
                    let mut icon = Icon::new(format!("{}-icon", step.name), "")
                        .with_utility_classes(icon_class)
                        .render(icon_asset.clone());
                    icon.attributes.push(("width".into(), icon_px.into()));
                    icon.attributes.push(("height".into(), icon_px.into()));
                    circle.children.push(icon);
                } else {
                    let num_class = format!(
                        "stepper-num stepper-num-{size_suffix}{}",
                        if is_checked {
                            " stepper-num-active"
                        } else {
                            ""
                        }
                    );
                    let mut num = Html::view_element(
                        "Text",
                        vec![
                            ("id".into(), format!("{}-num", step.name).into()),
                            ("class".into(), num_class.into()),
                        ],
                        false,
                    );
                    let mut text = Html::new();
                    text.text = Some((index + 1).to_string().into());
                    num.children.push(text);
                    circle.children.push(num);
                }
            }

            // Build the step label and optional description stack.
            let label_class = format!(
                "stepper-label stepper-label-{size_suffix}{}",
                if centered { " stepper-text-center" } else { "" }
            );
            let mut label_node = Html::view_element(
                "Text",
                vec![
                    ("id".into(), format!("{}-label", step.name).into()),
                    ("class".into(), label_class.into()),
                ],
                false,
            );
            let mut label_text = Html::new();
            label_text.text = Some(step.label.clone());
            label_node.children.push(label_text);

            let copy_class = if vertical {
                if is_last {
                    "stepper-copy stepper-copy-v"
                } else {
                    "stepper-copy stepper-copy-v stepper-copy-v-spaced"
                }
            } else if centered {
                "stepper-copy stepper-text-center"
            } else {
                "stepper-copy"
            };
            let mut copy = Html::view_element(
                "Stack",
                vec![
                    ("id".into(), format!("{}-copy", step.name).into()),
                    ("class".into(), copy_class.into()),
                    (
                        "align".into(),
                        if centered { "center" } else { "start" }.into(),
                    ),
                    ("spacing".into(), "2".into()),
                ],
                false,
            );
            copy.children.push(label_node);

            if let Some(description) = &step.description {
                let desc_class = format!(
                    "stepper-desc stepper-desc-{size_suffix}{}",
                    if centered { " stepper-text-center" } else { "" }
                );
                let mut desc_node = Html::view_element(
                    "Text",
                    vec![
                        ("id".into(), format!("{}-description", step.name).into()),
                        ("class".into(), desc_class.into()),
                    ],
                    false,
                );
                let mut desc_text = Html::new();
                desc_text.text = Some(description.clone());
                desc_node.children.push(desc_text);
                copy.children.push(desc_node);
            }

            // Build the trigger face with aligned indicator and connector geometry.
            let trigger_face = if vertical {
                let mut rail = Html::view_element(
                    "Stack",
                    vec![
                        ("id".into(), format!("{}-rail", step.name).into()),
                        (
                            "class".into(),
                            format!("stepper-rail stepper-rail-{size_suffix}").into(),
                        ),
                        ("axis".into(), "vertical".into()),
                        ("align".into(), "center".into()),
                        ("spacing".into(), "4".into()),
                    ],
                    false,
                );
                rail.children.push(circle);
                if !is_last {
                    let mut line_class =
                        format!("stepper-line stepper-line-v stepper-line-v-{size_suffix}");
                    if is_passed {
                        line_class.push_str(" stepper-line-passed");
                    }
                    rail.children.push(Html::view_element(
                        "Stack",
                        vec![
                            ("id".into(), format!("{}-line", step.name).into()),
                            ("class".into(), line_class.into()),
                        ],
                        false,
                    ));
                }
                let mut face = Html::view_element(
                    "Stack",
                    vec![
                        ("id".into(), format!("{}-face", step.name).into()),
                        ("class".into(), "stepper-face-v".into()),
                        ("axis".into(), "horizontal".into()),
                        ("spacing".into(), "8".into()),
                    ],
                    false,
                );
                face.children.push(rail);
                face.children.push(copy);
                face
            } else {
                let mut head = Html::view_element(
                    "Stack",
                    vec![
                        ("id".into(), format!("{}-head", step.name).into()),
                        (
                            "class".into(),
                            if centered {
                                "stepper-head stepper-head-center"
                            } else {
                                "stepper-head stepper-head-h"
                            }
                            .into(),
                        ),
                        ("axis".into(), "horizontal".into()),
                        ("align".into(), "center".into()),
                        ("spacing".into(), "4".into()),
                    ],
                    false,
                );
                if centered {
                    let left_class = if is_first {
                        format!("stepper-line-spacer stepper-line-h-{size_suffix}")
                    } else if left_passed {
                        format!(
                            "stepper-line stepper-line-h stepper-line-h-{size_suffix} stepper-line-passed"
                        )
                    } else {
                        format!("stepper-line stepper-line-h stepper-line-h-{size_suffix}")
                    };
                    head.children.push(Html::view_element(
                        "Stack",
                        vec![
                            ("id".into(), format!("{}-line-left", step.name).into()),
                            ("class".into(), left_class.into()),
                        ],
                        false,
                    ));
                }
                head.children.push(circle);
                if centered {
                    let right_class = if is_last {
                        format!("stepper-line-spacer stepper-line-h-{size_suffix}")
                    } else if is_passed {
                        format!(
                            "stepper-line stepper-line-h stepper-line-h-{size_suffix} stepper-line-passed"
                        )
                    } else {
                        format!("stepper-line stepper-line-h stepper-line-h-{size_suffix}")
                    };
                    head.children.push(Html::view_element(
                        "Stack",
                        vec![
                            ("id".into(), format!("{}-line", step.name).into()),
                            ("class".into(), right_class.into()),
                        ],
                        false,
                    ));
                } else if !is_last {
                    let mut line_class =
                        format!("stepper-line stepper-line-h stepper-line-h-{size_suffix}");
                    if is_passed {
                        line_class.push_str(" stepper-line-passed");
                    }
                    head.children.push(Html::view_element(
                        "Stack",
                        vec![
                            ("id".into(), format!("{}-line", step.name).into()),
                            ("class".into(), line_class.into()),
                        ],
                        false,
                    ));
                }

                let mut face = Html::view_element(
                    "Stack",
                    vec![
                        ("id".into(), format!("{}-face", step.name).into()),
                        (
                            "class".into(),
                            if centered {
                                "stepper-face-h stepper-face-center"
                            } else {
                                "stepper-face-h"
                            }
                            .into(),
                        ),
                        ("axis".into(), "vertical".into()),
                        (
                            "align".into(),
                            if centered { "center" } else { "start" }.into(),
                        ),
                        ("spacing".into(), "4".into()),
                    ],
                    false,
                );
                face.children.push(head);
                face.children.push(copy);
                face
            };

            let mut trigger_classes = String::from("stepper-trigger");
            if vertical {
                trigger_classes.push_str(" stepper-trigger-v");
            } else if centered || !is_last {
                trigger_classes.push_str(" stepper-trigger-grow");
            } else {
                trigger_classes.push_str(" stepper-trigger-last");
            }
            if !step.enabled {
                trigger_classes.push_str(" stepper-trigger-disabled");
            }
            trigger_classes.push_str(" selected-face");

            let mut trigger_btn =
                super::Button::new(step.name.clone(), step.label.clone(), self.action.clone())
                    .with_value(step.name.clone())
                    .with_selected(step.name == current)
                    .with_utility_classes(trigger_classes);
            if self.attach_state {
                trigger_btn = trigger_btn.with_action_state();
            }
            group
                .children
                .push(trigger_btn.render_with_content(trigger_face, step.enabled));
        }
        group
    }
}

fn set_attribute(node: &mut Html, key: &'static str, value: HtmlText) {
    if let Some((_, existing)) = node
        .attributes
        .iter_mut()
        .find(|(name, _)| name.name() == Some(key))
    {
        *existing = value;
    } else {
        node.attributes.push((key.into(), value));
    }
}

fn choice_group(name: Cow<'static, str>, label: &HtmlText, vertical: bool) -> Html {
    Html::view_element(
        "Stack",
        vec![
            ("id".into(), name.into()),
            ("a11y_label".into(), label.clone()),
            ("class".into(), RADIO_GROUP_CLASS.into()),
            (
                "axis".into(),
                if vertical { "vertical" } else { "horizontal" }.into(),
            ),
        ],
        false,
    )
}

/// A controlled group of named radio options with one shared tab stop.
#[derive(Clone, Debug)]
pub struct RadioGroup {
    name: Cow<'static, str>,
    label: HtmlText,
    options: Vec<(Radio, bool)>,
}

impl RadioGroup {
    /// Set the accessible group name and its named identity.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            options: Vec::new(),
        }
    }

    /// Append an option. Its enabled state controls selection and navigation.
    #[must_use]
    pub fn with_option(mut self, option: Radio, enabled: bool) -> Self {
        self.options.push((option, enabled));
        self
    }

    /// Render the active value and the chosen layout axis.
    #[must_use]
    pub fn render(&self, selected: &str, vertical: bool) -> Html {
        let mut group = choice_group(self.name.clone(), &self.label, vertical);
        let selected = self
            .options
            .iter()
            .position(|(option, _)| option.value.as_ref() == selected);
        group.children.extend(
            self.options
                .iter()
                .enumerate()
                .map(|(index, (option, enabled))| option.render(selected == Some(index), *enabled)),
        );
        group
    }
}
