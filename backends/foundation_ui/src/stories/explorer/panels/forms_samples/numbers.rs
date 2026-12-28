//! Demonstrate independent drafts, exact decimal steps and range guards.

use super::{
    input_error, ActionResult, Button, Context, Ctx, Document, Html, NumberInput, Site, TextInput,
};
use crate::{
    components::{visuals::Icon, TextInputSize},
    shared::input_format::InputFormat,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Example {
    Integer,
    Disabled,
    Suffix,
    Range,
    Amount,
    Dynamic,
    Quantity,
}

impl Example {
    const ALL: [Self; 7] = [
        Self::Integer,
        Self::Disabled,
        Self::Suffix,
        Self::Range,
        Self::Amount,
        Self::Dynamic,
        Self::Quantity,
    ];

    const DETAIL: [Self; 6] = [
        Self::Integer,
        Self::Disabled,
        Self::Suffix,
        Self::Range,
        Self::Amount,
        Self::Dynamic,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Integer => "number-input-default",
            Self::Disabled => "number-input-disabled",
            Self::Suffix => "number-input-suffix",
            Self::Range => "number-input-range",
            Self::Amount => "number-input-format",
            Self::Dynamic => "number-input-custom",
            Self::Quantity => "number-input-quantity",
        }
    }

    fn format(self) -> Option<InputFormat<'static>> {
        match self {
            Self::Suffix | Self::Range | Self::Quantity => Some(InputFormat::Digits),
            Self::Amount => Some(InputFormat::Decimal { fraction_digits: 2 }),
            Self::Dynamic => Some(InputFormat::Decimal { fraction_digits: 1 }),
            _ => None,
        }
    }

    fn labels(
        self,
        ctx: &Ctx,
    ) -> (
        std::borrow::Cow<'static, str>,
        std::borrow::Cow<'static, str>,
    ) {
        match self {
            Self::Integer => (
                foundation_i18n::text!(ctx, "Default"),
                foundation_i18n::text!(ctx, "Normal Integer"),
            ),
            Self::Disabled => (
                foundation_i18n::text!(ctx, "Disabled"),
                foundation_i18n::text!(ctx, "Disabled"),
            ),
            Self::Suffix => (
                foundation_i18n::text!(ctx, "Suffix"),
                foundation_i18n::text!(ctx, "Unsized Integer"),
            ),
            Self::Range => (
                foundation_i18n::text!(ctx, "Range"),
                foundation_i18n::text!(ctx, "Range"),
            ),
            Self::Amount => (
                foundation_i18n::text!(ctx, "Number format"),
                foundation_i18n::text!(ctx, "Mask pattern"),
            ),
            Self::Dynamic => (
                foundation_i18n::text!(ctx, "Custom style"),
                foundation_i18n::text!(ctx, "Styling"),
            ),
            Self::Quantity => (
                foundation_i18n::text!(ctx, "Quantity"),
                foundation_i18n::text!(ctx, "Quantity"),
            ),
        }
    }

    fn description(self, ctx: &Ctx) -> std::borrow::Cow<'static, str> {
        match self {
            Self::Integer => foundation_i18n::text!(ctx, "Application-managed step events."),
            Self::Disabled => foundation_i18n::text!(ctx, "Read-only disabled state."),
            Self::Suffix => foundation_i18n::text!(ctx, "Small size with a suffix action."),
            Self::Range => {
                foundation_i18n::text!(ctx, "Step buttons disable at the minimum and maximum.")
            }
            Self::Amount => foundation_i18n::text!(ctx, "Grouping, decimals, range, and step."),
            Self::Dynamic => {
                foundation_i18n::text!(ctx, "Appearance-free input with dynamic steps.")
            }
            Self::Quantity => foundation_i18n::text!(ctx, "Quantity"),
        }
    }
}

#[derive(Debug)]
pub(super) struct Numbers {
    drafts: [String; 7],
    last_integer: i64,
    show_help: bool,
}

impl Default for Numbers {
    fn default() -> Self {
        Self {
            drafts: ["1", "100", "", "10", "1234.56", "0.9", "8"].map(str::to_owned),
            last_integer: 1,
            show_help: false,
        }
    }
}

// Use integer units to prevent cumulative rounding when steps cross one.
fn scaled(value: &str, scale: u64) -> Option<u64> {
    let (whole, fraction) = value.split_once('.').unwrap_or((value, ""));
    let units = if whole.is_empty() {
        0
    } else {
        whole.parse::<u64>().ok()?
    };
    let decimals = if fraction.is_empty() {
        0
    } else {
        fraction.parse::<u64>().ok()?
    };
    let divisor = 10_u64.checked_pow(u32::try_from(fraction.len()).ok()?)?;
    units
        .checked_mul(scale)?
        .checked_add(decimals.checked_mul(scale.checked_div(divisor)?)?)
}

impl Numbers {
    fn candidate(&self, example: Example, up: bool) -> Option<String> {
        let text = &self.drafts[example as usize];
        match example {
            Example::Disabled => None,
            Example::Integer => self
                .last_integer
                .checked_add(if up { 1 } else { -1 })
                .map(|n| n.to_string()),
            Example::Suffix | Example::Range | Example::Quantity => {
                let current = if text.is_empty() && example == Example::Suffix {
                    0
                } else {
                    text.parse::<u64>().ok()?
                };
                let min = u64::from(example == Example::Quantity);
                let max = if example == Example::Suffix {
                    u64::MAX
                } else {
                    10
                };
                if !(min..=max).contains(&current) {
                    return None;
                }
                let next = if up {
                    current.checked_add(1)?
                } else {
                    current.checked_sub(1)?
                };
                (min..=max).contains(&next).then(|| next.to_string())
            }
            Example::Amount | Example::Dynamic => {
                let amount = example == Example::Amount;
                let scale = if amount { 100 } else { 10 };
                let n = scaled(text, scale)?;
                let step = if amount {
                    100 * scale
                } else if n < scale || (n == scale && !up) {
                    1
                } else {
                    5
                };
                let next = if up {
                    n.checked_add(step)?
                } else {
                    n.saturating_sub(step)
                };
                if n == next {
                    return None;
                }
                let whole = next / scale;
                let fraction = next % scale;
                Some(if amount {
                    format!("{whole}.{fraction:02}")
                } else {
                    format!("{whole}.{fraction}")
                })
            }
        }
    }

    fn control(&self, example: Example, ctx: &Ctx, action: &str) -> Html {
        let (_, label) = example.labels(ctx);
        let size = if example == Example::Suffix {
            TextInputSize::Small
        } else {
            TextInputSize::Medium
        };
        let mut field = TextInput::new(example.name(), label.clone())
            .with_placeholder(label)
            .with_size(size)
            .with_change(action.to_owned());
        if let Some(format) = example.format() {
            field = field.with_format(format);
        }
        if example == Example::Disabled {
            field = field.with_utility_classes("kit-number-disabled kit-number-field-medium");
        } else if size == TextInputSize::Medium {
            field = field.with_utility_classes("kit-number-field-medium");
        }
        let mut input = NumberInput::managed(field, action.to_owned())
            .with_size(size)
            .with_step_icons("/explorer-media/minus.svg", "/explorer-media/plus.svg");
        if example == Example::Disabled {
            input = input.with_utility_classes("kit-number-disabled");
        }
        if example == Example::Dynamic {
            input = input
                .with_appearance(false)
                .with_utility_classes("kit-number-custom");
        }
        if example == Example::Suffix {
            let info = foundation_i18n::text!(ctx, "Info");
            let mut info_icon = Icon::new("number-input-info-icon", info.clone())
                .with_utility_classes("icon-tint kit-number-suffix-icon")
                .render("/explorer-media/info.svg");
            info_icon.attributes.extend([
                ("width".into(), "14".into()),
                ("height".into(), "14".into()),
            ]);
            let info_btn = Button::new("number-input-info", info, action.to_owned())
                .with_value("info")
                .with_utility_classes("kit-number-suffix-btn center-face")
                .render_with_content(info_icon, true);
            input = input.with_suffix_element(info_btn);
        }
        input.render_steps_frame(
            self.drafts[example as usize].clone(),
            self.candidate(example, false).map(Into::into),
            self.candidate(example, true).map(Into::into),
            example != Example::Disabled,
        )
    }

    pub(super) fn render(&self, ctx: &Ctx, site: Site, action: &str) -> Html {
        if matches!(site, Site::Preview) {
            return self.control(Example::Quantity, ctx, action);
        }
        let sections = Example::DETAIL
            .into_iter()
            .map(|example| {
                let (title, _) = example.labels(ctx);
                let description = example.description(ctx);
                let control = self.control(example, ctx, action);
                let help = if example == Example::Suffix && self.show_help {
                    let message =
                        foundation_i18n::text!(ctx, "Enter digits only. The minimum is zero.");
                    Some(foundation_ui_runtime::html! {
                        <Text id="number-input-help" class="kit-number-help">{message}</Text>
                    })
                } else {
                    None
                };
                let section_id = format!("{}-section", example.name());
                let heading_id = format!("{}-heading", example.name());
                let desc_id = format!("{}-description", example.name());
                let frame_id = format!("{}-card", example.name());
                foundation_ui_runtime::html! {
                    <Stack id={section_id} class="kit-combo-section" spacing="0">
                        <Text id={heading_id} class="kit-combo-heading">{title}</Text>
                        <Text id={desc_id} class="kit-combo-description">{description}</Text>
                        <Stack id={frame_id} class="kit-combo-frame" align="center" spacing="0">
                            <Stack width="512" align="center" spacing="6" class="kit-number-wrap">
                                {control}
                                {help}
                            </Stack>
                        </Stack>
                    </Stack>
                }
            })
            .collect::<Vec<_>>();
        foundation_ui_runtime::html! {
            <Stack class="kit-number-page" spacing="36">{sections}</Stack>
        }
    }

    fn set(&mut self, example: Example, value: &str) {
        if example == Example::Integer {
            if let Ok(n) = value.parse() {
                self.last_integer = n;
            }
        }
        value.clone_into(&mut self.drafts[example as usize]);
    }
}

pub(super) const FIELDS: &[&str] = &[
    "number-input-default",
    "number-input-default-decrease",
    "number-input-default-increase",
    "number-input-suffix",
    "number-input-suffix-decrease",
    "number-input-suffix-increase",
    "number-input-info",
    "number-input-range",
    "number-input-range-decrease",
    "number-input-range-increase",
    "number-input-format",
    "number-input-format-decrease",
    "number-input-format-increase",
    "number-input-custom",
    "number-input-custom-decrease",
    "number-input-custom-increase",
    "number-input-quantity",
    "number-input-quantity-decrease",
    "number-input-quantity-increase",
];

pub(super) fn change<const SERVER: bool>(
    ctx: &Context,
    document: &mut Document,
    site: Site,
    field: &str,
    event: &str,
    value: &str,
) -> ActionResult {
    let numbers = &mut document.panel_state.forms_samples.number;
    if field == "number-input-info" && matches!(event, "tap" | "click") && value == "info" {
        numbers.show_help = !numbers.show_help;
        return site.replace::<SERVER>(ctx, document, "NumberInput");
    }
    let (name, direction) = if let Some(name) = field.strip_suffix("-decrease") {
        (name, Some(false))
    } else if let Some(name) = field.strip_suffix("-increase") {
        (name, Some(true))
    } else {
        (field, None)
    };
    let example = Example::ALL
        .into_iter()
        .find(|e| e.name() == name && *e != Example::Disabled)
        .ok_or_else(|| input_error("Choose an editable number field"))?;
    if let Some(up) = direction {
        if !matches!(event, "tap" | "click")
            || numbers.candidate(example, up).as_deref() != Some(value)
        {
            return Err(input_error("Use the available number step"));
        }
        numbers.set(example, value);
        return site.replace::<SERVER>(ctx, document, "NumberInput");
    }
    if event != "change"
        || example
            .format()
            .is_some_and(|format| format.display(value).is_none())
    {
        return Err(input_error("Use the accepted numeric format"));
    }
    let before = [false, true].map(|up| numbers.candidate(example, up));
    numbers.set(example, value);
    let after = [false, true].map(|up| numbers.candidate(example, up));
    // Replace only the changed buttons so the input keeps its draft and focus.
    for (index, direction) in ["decrease", "increase"].into_iter().enumerate() {
        if before[index] != after[index] {
            crate::stories::explorer::catalog::replace_sample_target::<SERVER>(
                ctx,
                document,
                "NumberInput",
                site,
                &format!("{name}-{direction}"),
            )?;
        }
    }
    Ok(())
}
