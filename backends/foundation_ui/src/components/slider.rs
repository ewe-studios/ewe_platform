//! A named slider with inclusive bounds and a configurable track scale.

use alloc::{
    borrow::Cow,
    format,
    string::{String, ToString},
    vec,
};

use foundation_ui_traits::{Html, HtmlText};

use crate::shared::slider::{SliderRange, SliderScale, SliderSelection};

/// A controlled slider. Its action receives a snapped value.
#[derive(Clone, Debug)]
pub struct Slider {
    name: Cow<'static, str>,
    label: HtmlText,
    range: SliderRange,
    scale: SliderScale,
    vertical: bool,
    value_text: Option<HtmlText>,
    utility_classes: Option<Cow<'static, str>>,
    action: Cow<'static, str>,
}

impl Slider {
    /// Set the named control, range and registered change action.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        range: SliderRange,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            range,
            scale: SliderScale::Linear,
            vertical: false,
            value_text: None,
            utility_classes: None,
            action: action.into(),
        }
    }

    /// Set the track scale. A logarithmic scale requires a positive minimum.
    #[must_use]
    pub fn with_scale(mut self, scale: SliderScale) -> Option<Self> {
        scale.is_valid(self.range).then_some(())?;
        self.scale = scale;
        Some(self)
    }

    /// Place the minimum at the bottom of the track.
    #[must_use]
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Give assistive technology the displayed value and units.
    #[must_use]
    pub fn with_value_text(mut self, value: impl Into<HtmlText>) -> Self {
        self.value_text = Some(value.into());
        self
    }

    /// Add utility classes to the rendered slider element.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Show the committed value and permit changes when enabled.
    #[must_use]
    pub fn render(&self, value: u32, enabled: bool) -> Html {
        let mut props = vec![
            ("id".into(), self.name.clone().into()),
            ("a11y_label".into(), self.label.clone()),
            ("range_min".into(), self.range.min().to_string().into()),
            ("range_max".into(), self.range.max().to_string().into()),
            (
                "range_step".into(),
                self.range.step().get().to_string().into(),
            ),
            ("slider_scale".into(), self.scale.name().into()),
            ("value".into(), self.range.snap(value).to_string().into()),
            (
                "enabled".into(),
                if enabled { "true" } else { "false" }.into(),
            ),
        ];
        if enabled {
            props.push(("ewe:on:change".into(), self.action.clone().into()));
        }
        let classes = match (self.vertical, self.utility_classes.as_deref()) {
            (true, Some(extra)) if !extra.is_empty() => Some(format!("slider-vertical {extra}")),
            (true, _) => Some(String::from("slider-vertical")),
            (false, Some(extra)) if !extra.is_empty() => Some(String::from(extra)),
            (false, _) => None,
        };
        if let Some(classes) = classes {
            props.push(("class".into(), classes.into()));
        }
        let mut slider = Html::view_element("Slider", props, false);
        if let Some(value) = &self.value_text {
            let mut text = Html::new();
            text.text = Some(value.clone());
            slider.children.push(text);
        }
        slider
    }
}

/// A range control with independently named lower and upper endpoints.
#[derive(Clone, Debug)]
pub struct RangeSlider {
    name: Cow<'static, str>,
    label: HtmlText,
    range: SliderRange,
    utility_classes: Option<Cow<'static, str>>,
    lower: Slider,
    upper: Slider,
}

impl RangeSlider {
    /// Set the shared scale and the separate endpoint labels and actions.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        range: SliderRange,
        lower: (HtmlText, Cow<'static, str>),
        upper: (HtmlText, Cow<'static, str>),
    ) -> Self {
        let name = name.into();
        Self {
            lower: Slider::new(format!("{name}-lower"), lower.0, range, lower.1),
            upper: Slider::new(format!("{name}-upper"), upper.0, range, upper.1),
            name,
            label: label.into(),
            range,
            utility_classes: None,
        }
    }

    /// Add utility classes to the rendered range slider element.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Set the scale shared by both endpoints.
    #[must_use]
    pub fn with_scale(mut self, scale: SliderScale) -> Option<Self> {
        self.lower = self.lower.with_scale(scale)?;
        self.upper = self.upper.with_scale(scale)?;
        Some(self)
    }

    /// Render both values. A coincident endpoint remains readable at its bound.
    #[must_use]
    pub fn render(&self, selection: SliderSelection, enabled: bool) -> Html {
        let mut lower = self.lower.clone();
        let mut upper = self.upper.clone();
        let low_value = self.range.snap(selection.lower());
        let high_value = self.range.snap(selection.upper());
        lower.range = SliderRange::including_fixed(self.range.min(), high_value, self.range.step())
            .unwrap_or(self.range);
        upper.range = SliderRange::including_fixed(low_value, self.range.max(), self.range.step())
            .unwrap_or(self.range);
        let mut props = vec![
            ("id".into(), self.name.clone().into()),
            ("a11y_label".into(), self.label.clone()),
            ("range_min".into(), self.range.min().to_string().into()),
            ("range_max".into(), self.range.max().to_string().into()),
            (
                "range_step".into(),
                self.range.step().get().to_string().into(),
            ),
            ("slider_scale".into(), self.lower.scale.name().into()),
            (
                "enabled".into(),
                if enabled { "true" } else { "false" }.into(),
            ),
        ];
        if let Some(extra) = self
            .utility_classes
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            props.push(("class".into(), String::from(extra).into()));
        }
        let mut group = Html::view_element("RangeSlider", props, false);
        group.children.push(lower.render(low_value, enabled));
        group.children.push(upper.render(high_value, enabled));
        group
    }
}
