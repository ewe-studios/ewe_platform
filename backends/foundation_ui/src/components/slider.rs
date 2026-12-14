//! A named slider with inclusive linear bounds.

use alloc::{borrow::Cow, string::ToString, vec};

use foundation_ui_traits::{Html, HtmlText};

use crate::shared::slider::SliderRange;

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
