use alloc::{borrow::Cow, vec};

use foundation_ui_traits::{Html, HtmlText};

/// A named modal presentation. The host owns focus while the dialog is open.
#[derive(Clone, Debug)]
pub struct Dialog {
    name: Cow<'static, str>,
    accessibility_label: HtmlText,
}

impl Dialog {
    /// Set the dialog's name and the label announced by the host.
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

    /// Render the modal content. Connect dismissal to a named cancel action.
    #[must_use]
    pub fn render(&self, content: Html) -> Html {
        let mut dialog = Html::view_element(
            "Modal",
            vec![
                ("id".into(), self.name.clone().into()),
                ("a11y_label".into(), self.accessibility_label.clone()),
            ],
            false,
        );
        dialog.children.push(content);
        dialog
    }
}
