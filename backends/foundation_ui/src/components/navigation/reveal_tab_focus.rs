//! Reusable helpers for nested keyboard focus reveal forms.

use alloc::{
    borrow::{Cow, ToOwned},
    format,
    string::String,
    vec,
    vec::Vec,
};

use foundation_ui_traits::{Html, HtmlText};

use super::RevealTabFocus;
use crate::components::TextInput;

/// One named field definition inside a `RevealTabFocus` form.
#[derive(Clone, Debug)]
pub struct RevealTabFocusField {
    /// Field number (1-based).
    pub number: usize,
    /// Stable input element identifier.
    pub id: Cow<'static, str>,
    /// Visible label beside the input.
    pub label: HtmlText,
    /// Placeholder text shown when the draft is empty.
    pub placeholder: HtmlText,
    /// Current draft value.
    pub value: String,
}

impl RevealTabFocusField {
    /// Build a numbered field definition with `Field N` and `Value N`.
    #[must_use]
    pub fn numbered(number: usize, id: impl Into<Cow<'static, str>>, value: impl Into<String>) -> Self {
        Self {
            number,
            id: id.into(),
            label: format!("Field {number}").into(),
            placeholder: format!("Value {number}").into(),
            value: value.into(),
        }
    }
}

impl RevealTabFocus {
    /// Render one labeled input row with stable identifiers for label and row container.
    #[must_use]
    pub fn labeled_row(
        row_id: impl Into<HtmlText>,
        label_id: impl Into<HtmlText>,
        label_text: impl Into<HtmlText>,
        input: Html,
        row_classes: impl Into<HtmlText>,
        label_classes: impl Into<HtmlText>,
    ) -> Html {
        let mut label_node = Html::view_element(
            "Text",
            vec![
                ("id".into(), label_id.into()),
                ("class".into(), label_classes.into()),
            ],
            false,
        );
        label_node.children.push(Html {
            text: Some(label_text.into()),
            ..Html::new()
        });
        let mut row = Html::view_element(
            "Stack",
            vec![
                ("id".into(), row_id.into()),
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("class".into(), row_classes.into()),
            ],
            false,
        );
        row.children.extend([label_node, input]);
        row
    }

    /// Render the nested fourteen-field form with fields 5 through 10 inside `inner`.
    /// `classes` specifies `[input_classes, row_classes, label_classes]`.
    #[must_use]
    pub fn render_nested_form(
        &self,
        inner: &Self,
        fields: &[RevealTabFocusField],
        change_action: &str,
        attach_state: bool,
        classes: [&str; 3],
    ) -> Html {
        let [input_classes, row_classes, label_classes] = classes;
        let build_row = |field: &RevealTabFocusField| {
            let mut input = TextInput::new(field.id.clone(), field.label.clone())
                .with_placeholder(field.placeholder.clone())
                .with_change(change_action.to_owned())
                .with_public_draft()
                .with_utility_classes(input_classes.to_owned());
            if attach_state {
                input = input.with_action_state();
            }
            let rendered = input.render(field.value.clone());
            Self::labeled_row(
                format!("{}-row", field.id),
                format!("{}-label", field.id),
                field.label.clone(),
                rendered,
                row_classes.to_owned(),
                label_classes.to_owned(),
            )
        };

        let mut outer_rows = Vec::with_capacity(fields.len().saturating_sub(5));
        let mut inner_rows = Vec::new();
        for (index, field) in fields.iter().enumerate() {
            let row = build_row(field);
            if (4..10).contains(&index) {
                inner_rows.push(row);
            } else {
                if index == 10 && !inner_rows.is_empty() {
                    outer_rows.push(inner.render(inner_rows));
                    inner_rows = Vec::new();
                }
                outer_rows.push(row);
            }
        }
        if !inner_rows.is_empty() {
            outer_rows.push(inner.render(inner_rows));
        }
        self.render(outer_rows)
    }
}
