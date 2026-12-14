//! A named slider with inclusive linear bounds.

use alloc::{borrow::Cow, format, string::ToString, vec};

use foundation_ui_traits::{Html, HtmlText};

use crate::shared::slider::{SliderRange, SliderSelection};

/// A controlled linear slider. Its action receives a snapped value.
#[derive(Clone, Debug)]
pub struct Slider {
    name: Cow<'static, str>,
    label: HtmlText,
    range: SliderRange,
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
            action: action.into(),
        }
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
            ("value".into(), self.range.snap(value).to_string().into()),
            (
                "enabled".into(),
                if enabled { "true" } else { "false" }.into(),
            ),
        ];
        if enabled {
            props.push(("ewe:on:change".into(), self.action.clone().into()));
        }
        Html::view_element("Slider", props, false)
    }
}

/// A range control with independently named lower and upper endpoints.
#[derive(Clone, Debug)]
pub struct RangeSlider {
    name: Cow<'static, str>,
    label: HtmlText,
    range: SliderRange,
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
        }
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
        let mut group = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("a11y_label".into(), self.label.clone()),
            ],
            false,
        );
        group.children.push(lower.render(low_value, enabled));
        group.children.push(upper.render(high_value, enabled));
        group
    }
}
