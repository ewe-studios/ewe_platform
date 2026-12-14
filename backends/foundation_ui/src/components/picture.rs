use alloc::{borrow::Cow, vec};

use foundation_ui_traits::{Html, HtmlText};

/// A named image with a persistent text alternative.
#[derive(Clone, Debug)]
pub struct Picture {
    name: Cow<'static, str>,
    accessibility_label: HtmlText,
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
        }
    }

    /// Render a source through the host's ordinary image loader.
    #[must_use]
    pub fn render(&self, source: impl Into<HtmlText>) -> Html {
        Html::view_element(
            "Image",
            vec![
                ("id".into(), self.name.clone().into()),
                ("a11y_label".into(), self.accessibility_label.clone()),
                ("source".into(), source.into()),
            ],
            false,
        )
    }
}
