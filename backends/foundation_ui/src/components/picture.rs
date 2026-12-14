use alloc::{borrow::Cow, vec, vec::Vec};

use foundation_ui_traits::{AttrName, Html, HtmlText};

/// A named image with a persistent text alternative.
#[derive(Clone, Debug)]
pub struct Picture {
    name: Cow<'static, str>,
    accessibility_label: HtmlText,
    utility_classes: Option<Cow<'static, str>>,
}

impl Picture {
    /// Set the image's stable name and the description that the host announces.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        accessibility_label: impl Into<HtmlText>,
    ) -> Self {
        Self {
            name: name.into(),
            accessibility_label: accessibility_label.into(),
            utility_classes: None,
        }
    }

    /// Apply caller-owned utility classes to the image.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Render a source through the host's ordinary image loader.
    #[must_use]
    pub fn render(&self, source: impl Into<HtmlText>) -> Html {
        self.render_node("Image", vec![("source".into(), source.into())])
    }

    pub(super) fn render_node(
        &self,
        tag: &'static str,
        specific: Vec<(AttrName, HtmlText)>,
    ) -> Html {
        let mut attributes = vec![
            ("id".into(), self.name.clone().into()),
            ("a11y_label".into(), self.accessibility_label.clone()),
        ];
        if let Some(classes) = &self.utility_classes {
            attributes.push(("class".into(), classes.clone().into()));
        }
        attributes.extend(specific);
        Html::view_element(tag, attributes, false)
    }

    /// Show the image and its description. Omit the image when its source is unavailable.
    #[must_use]
    pub fn render_with_description(
        &self,
        source: Option<HtmlText>,
        description_name: impl Into<Cow<'static, str>>,
    ) -> Html {
        let mut description = Html::view_element(
            "Text",
            vec![("id".into(), description_name.into().into())],
            false,
        );
        let mut text = Html::new();
        text.text = Some(self.accessibility_label.clone());
        description.children.push(text);

        let mut content = Html::view_element(
            "Stack",
            vec![("class".into(), "picture-with-description".into())],
            false,
        );
        content
            .children
            .extend(source.map(|source| self.render(source)));
        content.children.push(description);
        content
    }
}
