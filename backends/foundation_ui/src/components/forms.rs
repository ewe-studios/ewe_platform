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

    /// Send accepted changes to the registered action.
    #[must_use]
    pub fn with_change(mut self, action: impl Into<Cow<'static, str>>) -> Self {
        self.0 = self.0.with_change(action);
        self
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

/// Where a form field places its visible label relative to its control.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FormLabelPlacement {
    /// Place the visible label before the control.
    #[default]
    Above,
    /// Place the visible label after the control.
    Below,
}

/// A named form field that pairs a visible label and supporting text with a control.
#[derive(Clone, Debug)]
pub struct FormField {
    name: Cow<'static, str>,
    label: HtmlText,
    label_placement: FormLabelPlacement,
    helper: Option<HtmlText>,
    error: Option<HtmlText>,
    utility_classes: Option<Cow<'static, str>>,
}

impl FormField {
    /// Define the field container identity and its visible label.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            label_placement: FormLabelPlacement::Above,
            helper: None,
            error: None,
            utility_classes: None,
        }
    }

    /// Place the visible label above or below the wrapped control.
    #[must_use]
    pub const fn with_label_placement(mut self, placement: FormLabelPlacement) -> Self {
        self.label_placement = placement;
        self
    }

    /// Show optional helper text after the control.
    #[must_use]
    pub fn with_helper(mut self, helper: impl Into<HtmlText>) -> Self {
        self.helper = Some(helper.into());
        self
    }

    /// Show optional validation error text after the control.
    #[must_use]
    pub fn with_error(mut self, error: impl Into<HtmlText>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Append caller-owned utility classes after the field class.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Render the field container around the supplied control.
    #[must_use]
    pub fn render(&self, control: Html) -> Html {
        let mut classes = alloc::string::String::from("form-field");
        if self.error.is_some() {
            classes.push_str(" form-field-invalid");
        }
        if let Some(extra) = self
            .utility_classes
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            classes.push(' ');
            classes.push_str(extra);
        }
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("class".into(), classes.into()),
            ],
            false,
        );
        let label = text_element(
            format!("{}-label", self.name),
            "form-field-label",
            self.label.clone(),
        );
        match self.label_placement {
            FormLabelPlacement::Above => {
                container.children.push(label);
                container.children.push(control);
            }
            FormLabelPlacement::Below => {
                container.children.push(control);
                container.children.push(label);
            }
        }
        if let Some(helper) = &self.helper {
            container.children.push(text_element(
                format!("{}-helper", self.name),
                "form-field-helper",
                helper.clone(),
            ));
        }
        if let Some(error) = &self.error {
            container.children.push(text_element(
                format!("{}-error", self.name),
                "form-field-error",
                error.clone(),
            ));
        }
        container
    }
}

/// A named form container that groups rendered fields and actions.
#[derive(Clone, Debug)]
pub struct Form {
    name: Cow<'static, str>,
    fields: Vec<Html>,
    utility_classes: Option<Cow<'static, str>>,
}

impl Form {
    /// Define the form container identity.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>) -> Self {
        Self {
            name: name.into(),
            fields: Vec::new(),
            utility_classes: None,
        }
    }

    /// Append one rendered field or action node to the form.
    #[must_use]
    pub fn with_field(mut self, field: Html) -> Self {
        self.fields.push(field);
        self
    }

    /// Append multiple rendered field or action nodes in order.
    #[must_use]
    pub fn with_fields(mut self, fields: impl IntoIterator<Item = Html>) -> Self {
        self.fields.extend(fields);
        self
    }

    /// Append caller-owned utility classes after the form class.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Render the form container with all added children in order.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut classes = alloc::string::String::from("form");
        if let Some(extra) = self
            .utility_classes
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            classes.push(' ');
            classes.push_str(extra);
        }
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("class".into(), classes.into()),
            ],
            false,
        );
        container.children.extend(self.fields.iter().cloned());
        container
    }
}

fn text_element(id: alloc::string::String, class: &'static str, content: HtmlText) -> Html {
    let mut node = Html::view_element(
        "Text",
        vec![("id".into(), id.into()), ("class".into(), class.into())],
        false,
    );
    let mut value = Html::new();
    value.text = Some(content);
    node.children.push(value);
    node
}
