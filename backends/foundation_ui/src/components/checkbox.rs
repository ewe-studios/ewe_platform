use alloc::{borrow::Cow, vec};

use foundation_ui_traits::{Html, HtmlText};

use crate::shared::ui_base::CheckState;

/// Indicator size for a checkbox. Medium keeps the default host size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CheckboxSize {
    /// The smallest indicator.
    XSmall,
    /// One step below medium.
    Small,
    /// The default indicator.
    #[default]
    Medium,
    /// One step above medium.
    Large,
}

/// Placement of a checkbox's visible label relative to the indicator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CheckboxLabelPlacement {
    /// Keep the label accessible only without a visible text node.
    #[default]
    Hidden,
    /// Render the visible label text inside the checkbox element.
    Inline,
    /// Render a horizontal row with the text label before the checkbox.
    Leading,
    /// Render a horizontal row with the checkbox before the text label.
    Trailing,
}

impl CheckboxLabelPlacement {
    /// Choose trailing label order on native surfaces and leading order on web surfaces.
    #[must_use]
    pub const fn for_native(native: bool) -> Self {
        if native {
            Self::Trailing
        } else {
            Self::Leading
        }
    }
}

/// WHY: Share checked, unchecked, and mixed states across application hosts.
///
/// WHAT: Represent a named checkbox in a Foundation application view.
///
/// HOW: Store checked and indeterminate values as Boolean template properties.
/// The application owns the value. The host reports the requested checked value.
#[derive(Clone, Debug)]
pub struct Checkbox {
    name: Cow<'static, str>,
    accessibility_label: HtmlText,
    action: Cow<'static, str>,
    attach_state: bool,
    size: Option<CheckboxSize>,
    utility_classes: Option<Cow<'static, str>>,
    label_placement: CheckboxLabelPlacement,
    row_classes: Option<Cow<'static, str>>,
    row_spacing: Option<Cow<'static, str>>,
}

impl Checkbox {
    /// WHY: Keep checkbox identity stable across full views and named updates.
    ///
    /// WHAT: Store the name, accessible label, and registered change action.
    ///
    /// HOW: Keep each value until the component renders a view.
    /// Use an action reference that starts with `host:` or `server:`.
    ///
    /// # Panics
    /// Never panics.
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
            utility_classes: None,
            label_placement: CheckboxLabelPlacement::Hidden,
            row_classes: None,
            row_spacing: None,
        }
    }

    /// Set the indicator size without changing the label or the selection.
    #[must_use]
    pub fn with_size(mut self, size: CheckboxSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Append caller-owned utility classes after the checkbox size class.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Display the accessible label as visible text inside the checkbox element.
    #[must_use]
    pub const fn with_visible_label(mut self) -> Self {
        self.label_placement = CheckboxLabelPlacement::Inline;
        self
    }

    /// Choose how the visible label is placed relative to the checkbox indicator.
    #[must_use]
    pub const fn with_label_placement(mut self, placement: CheckboxLabelPlacement) -> Self {
        self.label_placement = placement;
        self
    }

    /// Set utility classes on the horizontal wrapper row used by leading and trailing labels.
    #[must_use]
    pub fn with_row_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.row_classes = Some(classes.into());
        self
    }

    /// Set the spacing on the horizontal wrapper row used by leading and trailing labels.
    #[must_use]
    pub fn with_row_spacing(mut self, spacing: impl Into<Cow<'static, str>>) -> Self {
        self.row_spacing = Some(spacing.into());
        self
    }

    /// Render horizontal supporting text with an inline link button between two text segments.
    #[must_use]
    pub fn render_inline_link_help(
        id: impl Into<Cow<'static, str>>,
        before_id: impl Into<Cow<'static, str>>,
        before_text: impl Into<HtmlText>,
        link: Html,
        after_id: impl Into<Cow<'static, str>>,
        after_text: impl Into<HtmlText>,
    ) -> Html {
        let mut before =
            Html::view_element("Text", vec![("id".into(), before_id.into().into())], false);
        before.children.push(Html {
            text: Some(before_text.into()),
            ..Html::new()
        });
        let mut after =
            Html::view_element("Text", vec![("id".into(), after_id.into().into())], false);
        after.children.push(Html {
            text: Some(after_text.into()),
            ..Html::new()
        });
        let mut stack = Html::view_element(
            "Stack",
            vec![
                ("id".into(), id.into().into()),
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("spacing".into(), "4".into()),
            ],
            false,
        );
        stack.children.extend([before, link, after]);
        stack
    }

    /// WHY: Protect a server action with the state of its mounted view.
    ///
    /// WHAT: Attach signed view state to each accepted change.
    ///
    /// HOW: Mark the rendered checkbox for the runtime state property.
    ///
    /// # Panics
    /// Never panics.
    #[must_use]
    pub fn with_action_state(mut self) -> Self {
        self.attach_state = true;
        self
    }

    /// WHY: Show the application value and report accepted user changes.
    ///
    /// WHAT: Render the committed checkbox state for the selected host.
    ///
    /// HOW: Send checked and mixed state through distinct Boolean properties.
    /// A disabled checkbox has no change action. An indeterminate checkbox exposes a mixed state.
    /// Its stored checked value remains false.
    ///
    /// # Panics
    /// Never panics.
    #[must_use]
    pub fn render(&self, state: CheckState, enabled: bool) -> Html {
        let mut attributes = vec![
            ("id".into(), self.name.clone().into()),
            ("a11y_label".into(), self.accessibility_label.clone()),
            (
                "checked".into(),
                boolean_property(state == CheckState::Checked).into(),
            ),
            (
                "indeterminate".into(),
                boolean_property(state == CheckState::Indeterminate).into(),
            ),
            ("enabled".into(), boolean_property(enabled).into()),
        ];
        let mut classes = alloc::vec::Vec::new();
        if let Some(size) = self.size {
            classes.push(match size {
                CheckboxSize::XSmall => "checkbox-xsmall",
                CheckboxSize::Small => "checkbox-small",
                CheckboxSize::Medium => "checkbox-medium",
                CheckboxSize::Large => "checkbox-large",
            });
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
        if enabled {
            attributes.push(("ewe:on:change".into(), self.action.clone().into()));
        }
        let mut node = Html::view_element("Checkbox", attributes, self.attach_state && enabled);
        match self.label_placement {
            CheckboxLabelPlacement::Hidden => node,
            CheckboxLabelPlacement::Inline => {
                let mut label = Html::new();
                label.text = Some(self.accessibility_label.clone());
                node.children.push(label);
                node
            }
            CheckboxLabelPlacement::Leading | CheckboxLabelPlacement::Trailing => {
                let mut label = Html::view_element("Text", alloc::vec::Vec::new(), false);
                label.children.push(Html {
                    text: Some(self.accessibility_label.clone()),
                    ..Html::new()
                });
                let mut row_attrs = vec![
                    ("axis".into(), "horizontal".into()),
                    ("align".into(), "center".into()),
                    (
                        "spacing".into(),
                        self.row_spacing
                            .clone()
                            .unwrap_or(Cow::Borrowed("10"))
                            .into(),
                    ),
                ];
                if let Some(classes) = self
                    .row_classes
                    .as_ref()
                    .filter(|classes| !classes.is_empty())
                {
                    row_attrs.push(("class".into(), classes.clone().into()));
                }
                let mut row = Html::view_element("Stack", row_attrs, false);
                if self.label_placement == CheckboxLabelPlacement::Leading {
                    row.children.extend([label, node]);
                } else {
                    row.children.extend([node, label]);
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
