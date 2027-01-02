//! Reusable helpers for status bar regions, passive metrics, and commands.

use alloc::{
    borrow::{Cow, ToOwned},
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use foundation_ui_traits::{Html, HtmlText};

use super::StatusBar;
use crate::components::{
    overlays::{Progress, ProgressFormat, Tooltip},
    visuals::Icon,
    Button,
};

fn with_icon_tint(classes: &str) -> String {
    if classes.split_whitespace().any(|token| token == "icon-tint") {
        classes.to_owned()
    } else if classes.is_empty() {
        "icon-tint".to_owned()
    } else {
        format!("icon-tint {classes}")
    }
}

impl StatusBar {
    /// Wrap items in a named horizontal status bar region.
    #[must_use]
    pub fn region(
        name: impl Into<HtmlText>,
        classes: impl Into<HtmlText>,
        items: Vec<Html>,
    ) -> Html {
        let classes = classes.into();
        let mut attributes = vec![
            ("id".into(), name.into()),
            ("axis".into(), "horizontal".into()),
            ("align".into(), "center".into()),
        ];
        if !classes.is_empty() {
            attributes.push(("class".into(), classes));
        }
        let mut stack = Html::view_element("Stack", attributes, false);
        stack.children = items;
        stack
    }

    /// Build a status bar text-and-icon command button with optional desktop tooltip.
    #[must_use]
    #[allow(
        clippy::too_many_arguments,
        reason = "Status command configures label, icon, action, tooltip, and classes"
    )]
    pub fn command(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        icon: Option<(&'static str, &'static str, &'static str)>,
        action: impl Into<Cow<'static, str>>,
        value: impl Into<HtmlText>,
        tooltip: Option<(Cow<'static, str>, HtmlText)>,
        button_classes: impl Into<Cow<'static, str>>,
        face_classes: impl Into<HtmlText>,
        label_classes: impl Into<HtmlText>,
        attach_state: bool,
    ) -> Html {
        let name = name.into();
        let label = label.into();
        let mut button = Button::new(name.clone(), label.clone(), action)
            .with_value(value)
            .with_utility_classes(button_classes);
        if attach_state {
            button = button.with_action_state();
        }
        let rendered = if let Some((icon_id, asset, icon_classes)) = icon {
            let mut icon_node = Icon::new(icon_id, "")
                .with_utility_classes(with_icon_tint(icon_classes))
                .render(asset);
            icon_node.attributes.extend([
                ("width".into(), "12".into()),
                ("height".into(), "12".into()),
            ]);
            let mut text_node = Html::view_element(
                "Text",
                vec![
                    ("id".into(), format!("{name}-label").into()),
                    ("class".into(), label_classes.into()),
                ],
                false,
            );
            text_node.children.push(Html {
                text: Some(label),
                ..Html::new()
            });
            let mut face = Html::view_element(
                "Stack",
                vec![
                    ("axis".into(), "horizontal".into()),
                    ("align".into(), "center".into()),
                    ("class".into(), face_classes.into()),
                ],
                false,
            );
            face.children.extend([icon_node, text_node]);
            button.render_with_content(face, true)
        } else {
            button.render(true)
        };
        if let Some((tip_id, tip_text)) = tooltip {
            Tooltip::new(tip_id, tip_text)
                .with_desktop_trigger()
                .render(Some(rendered))
        } else {
            rendered
        }
    }

    /// Build a passive icon-and-count or icon-and-text status readout with no action.
    #[must_use]
    #[allow(
        clippy::too_many_arguments,
        reason = "Passive metric configures row, icon, value label, and classes"
    )]
    pub fn passive_item(
        row_id: impl Into<HtmlText>,
        icon: Option<(&'static str, &'static str, &'static str)>,
        text_id: impl Into<HtmlText>,
        text: impl Into<HtmlText>,
        row_classes: impl Into<HtmlText>,
        text_classes: impl Into<HtmlText>,
    ) -> Html {
        let mut children = Vec::with_capacity(2);
        if let Some((icon_id, asset, icon_classes)) = icon {
            let mut icon_node = Icon::new(icon_id, "")
                .with_utility_classes(with_icon_tint(icon_classes))
                .render(asset);
            icon_node.attributes.extend([
                ("width".into(), "12".into()),
                ("height".into(), "12".into()),
            ]);
            children.push(icon_node);
        }
        let mut text_node = Html::view_element(
            "Text",
            vec![
                ("id".into(), text_id.into()),
                ("class".into(), text_classes.into()),
            ],
            false,
        );
        text_node.children.push(Html {
            text: Some(text.into()),
            ..Html::new()
        });
        children.push(text_node);
        Self::region(row_id, row_classes, children)
    }

    /// Build a radial progress ring beside a passive status label.
    #[must_use]
    #[allow(
        clippy::too_many_arguments,
        reason = "Progress status configures ring, value, label, and classes"
    )]
    pub fn progress_item(
        row_id: impl Into<HtmlText>,
        ring_id: impl Into<Cow<'static, str>>,
        percent: u16,
        text_id: impl Into<HtmlText>,
        text: impl Into<HtmlText>,
        row_classes: impl Into<HtmlText>,
        ring_classes: impl Into<Cow<'static, str>>,
        text_classes: impl Into<HtmlText>,
    ) -> Html {
        let ring_id = ring_id.into();
        let clamped_percent = percent.min(100);
        let mut ring = Progress::new(ring_id.clone(), "")
            .with_value(u64::from(clamped_percent), 100)
            .render_track(ring_id, ProgressFormat::Radial);
        let extra_classes = ring_classes.into();
        let existing_classes = ring
            .attributes
            .iter()
            .find(|(key, _)| key.name() == Some("class"))
            .map_or_else(String::new, |(_, value)| value.as_ref().to_owned());
        let ring_classes = if existing_classes.is_empty() {
            format!("progress-track progress-radial progress-ring {extra_classes}")
        } else {
            format!("{existing_classes} progress-ring {extra_classes}")
        };
        for (attr_name, attr_value) in [
            ("width", "16"),
            ("height", "16"),
            ("class", ring_classes.as_str()),
            ("value", &clamped_percent.to_string()),
        ] {
            if let Some((_, existing)) = ring
                .attributes
                .iter_mut()
                .find(|(key, _)| key.name() == Some(attr_name))
            {
                *existing = attr_value.to_owned().into();
            } else {
                ring.attributes
                    .push((attr_name.into(), attr_value.to_owned().into()));
            }
        }
        let mut label_node = Html::view_element(
            "Text",
            vec![
                ("id".into(), text_id.into()),
                ("class".into(), text_classes.into()),
            ],
            false,
        );
        label_node.children.push(Html {
            text: Some(text.into()),
            ..Html::new()
        });
        Self::region(row_id, row_classes, vec![ring, label_node])
    }
}
