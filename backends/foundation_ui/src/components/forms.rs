//! Public controls for entering and correcting values.

use alloc::{borrow::Cow, format, string::ToString, vec, vec::Vec};
use core::{num::NonZeroU64, ops::RangeInclusive};

use foundation_ui_traits::{Html, HtmlText};

use crate::shared::{
    input_format::CLEAR_FIELD,
    phone_mask::SELECT_ALL_INPUT_CLASS,
    whole_number::{WholeNumberError, WholeNumberFormat},
};

use super::{Button, TextInput};

/// Bounds, step and digit rules for a whole number field.
#[derive(Clone, Debug)]
pub struct NumberInputRange {
    allowed: RangeInclusive<u64>,
    step: NonZeroU64,
    format: WholeNumberFormat,
}

impl NumberInputRange {
    /// Set the inclusive bounds, step size and locale format.
    #[must_use]
    pub const fn new(
        allowed: RangeInclusive<u64>,
        step: NonZeroU64,
        format: WholeNumberFormat,
    ) -> Self {
        Self {
            allowed,
            step,
            format,
        }
    }
}

/// A named numeric field with independent decrease and increase actions.
#[derive(Clone, Debug)]
pub struct NumberInput<R = NumberInputRange> {
    field: TextInput,
    range: R,
    decrease: Button,
    increase: Button,
    suffix: Option<Button>,
}

impl NumberInput {
    /// Use the field name to name both step actions.
    /// The step action receives the requested value as decimal digits.
    #[must_use]
    pub fn new(
        field: TextInput,
        range: NumberInputRange,
        step_action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self::build(field, range, step_action.into())
    }

    /// Require a complete draft within the configured range.
    ///
    /// # Errors
    /// Returns a format or range error. The draft remains available for correction.
    pub fn parse(&self, draft: &str) -> Result<u64, WholeNumberError> {
        self.range.format.parse(draft, self.range.allowed.clone())
    }

    /// Show the draft and enable only steps that change its accepted value.
    #[must_use]
    pub fn render(&self, draft: impl Into<HtmlText>) -> Html {
        let draft = draft.into();
        let current = self.parse(draft.as_ref()).ok();
        let step = self.range.step.get();
        let decrease = current
            .map(|value| value.saturating_sub(step).max(*self.range.allowed.start()))
            .filter(|candidate| Some(*candidate) != current);
        let increase = current
            .map(|value| value.saturating_add(step).min(*self.range.allowed.end()))
            .filter(|candidate| Some(*candidate) != current);
        self.render_values(
            draft,
            decrease.map(|n| n.to_string().into()),
            increase.map(|n| n.to_string().into()),
            true,
        )
    }
}

impl NumberInput<()> {
    /// Let the application supply signed or fractional step values.
    #[must_use]
    pub fn managed(field: TextInput, step_action: impl Into<Cow<'static, str>>) -> Self {
        Self::build(field, (), step_action.into())
    }

    /// Show a draft and supply each available step as its own action value.
    /// A missing step disables its button. A disabled group accepts no edits or actions.
    #[must_use]
    pub fn render_steps(
        &self,
        draft: impl Into<HtmlText>,
        decrease: Option<HtmlText>,
        increase: Option<HtmlText>,
        enabled: bool,
    ) -> Html {
        self.render_values(draft.into(), decrease, increase, enabled)
    }
}

impl<R> NumberInput<R> {
    fn build(field: TextInput, range: R, action: Cow<'static, str>) -> Self {
        let decrease = Button::new(
            format!("{}-decrease", field.name()),
            "Decrease",
            action.clone(),
        );
        let increase = Button::new(format!("{}-increase", field.name()), "Increase", action);
        Self {
            field,
            range,
            decrease,
            increase,
            suffix: None,
        }
    }

    /// Add a named action after the step buttons.
    #[must_use]
    pub fn with_suffix(mut self, button: Button) -> Self {
        self.suffix = Some(button);
        self
    }

    fn render_values(
        &self,
        draft: HtmlText,
        decrease: Option<HtmlText>,
        increase: Option<HtmlText>,
        enabled: bool,
    ) -> Html {
        let step = |button: &Button, value: Option<HtmlText>| match value {
            Some(value) if enabled => button.clone().with_value(value).render(true),
            _ => button.render(false),
        };
        let mut group =
            Html::view_element("Stack", vec![("axis".into(), "horizontal".into())], false);
        group.children = vec![
            step(&self.decrease, decrease),
            self.field.render_enabled(draft, enabled),
            step(&self.increase, increase),
        ];
        if let Some(suffix) = &self.suffix {
            group.children.push(suffix.render(enabled));
        }
        group
    }
}

/// An editable field with separately named actions next to it.
#[derive(Clone, Debug)]
pub struct InputGroup {
    name: Cow<'static, str>,
    field: TextInput,
    addons: Vec<Button>,
    select_all: Option<(Cow<'static, str>, HtmlText)>,
}

impl InputGroup {
    /// Name the group without changing the field name used for editing.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, field: TextInput) -> Self {
        Self {
            name: name.into(),
            field,
            addons: Vec::new(),
            select_all: None,
        }
    }

    /// Append an action with its own name, label and binding.
    #[must_use]
    pub fn with_addon(mut self, button: Button) -> Self {
        self.addons.push(button);
        self
    }

    /// Clear this field and return focus to it on desktop.
    /// The supplied button action handles the same operation on other hosts.
    #[must_use]
    pub fn with_clear_action(mut self, button: Button) -> Self {
        self.addons.push(
            button
                .with_value(self.field.name().to_string())
                .append_class(CLEAR_FIELD),
        );
        self
    }

    /// Add a desktop-local control that selects the named input's text.
    #[must_use]
    pub fn with_select_all(
        mut self,
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
    ) -> Self {
        self.select_all = Some((name.into(), label.into()));
        self
    }

    /// Render the field and its actions in one row.
    #[must_use]
    pub fn render(&self, draft: impl Into<HtmlText>, enabled: bool) -> Html {
        let mut group = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("axis".into(), "horizontal".into()),
            ],
            false,
        );
        let field = if self.select_all.is_some() {
            self.field.clone().with_local_selection()
        } else {
            self.field.clone()
        };
        group.children.push(field.render_enabled(draft, enabled));
        if let Some((name, label)) = self.select_all.as_ref() {
            let mut addon = Html::view_element(
                "Button",
                vec![
                    ("id".into(), name.clone().into()),
                    ("a11y_label".into(), label.clone()),
                    ("class".into(), SELECT_ALL_INPUT_CLASS.into()),
                    ("value".into(), self.field.name().to_string().into()),
                    (
                        "enabled".into(),
                        if enabled { "true" } else { "false" }.into(),
                    ),
                ],
                false,
            );
            let mut text = Html::new();
            text.text = Some(label.clone());
            addon.children.push(text);
            group.children.push(addon);
        }
        group
            .children
            .extend(self.addons.iter().map(|addon| addon.render(enabled)));
        group
    }
}

/// An editable draft that preserves newline characters.
#[derive(Clone, Debug)]
pub struct Textarea(TextInput);

impl Textarea {
    /// Set the field identity and its accessible name.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self(TextInput::new(name, label))
    }

    /// Send a submission on Enter. Without this action, Enter adds a newline.
    #[must_use]
    pub fn with_submit(mut self, action: impl Into<Cow<'static, str>>) -> Self {
        self.0 = self.0.with_submit(action);
        self
    }

    /// Keep the current draft and its line breaks in the named field.
    #[must_use]
    pub fn render(&self, draft: impl Into<HtmlText>, enabled: bool) -> Html {
        self.0.render_as("Textarea", draft, enabled)
    }
}
