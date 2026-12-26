//! Headless, themeable layout primitives for `Shell` workspaces.

use alloc::{borrow::Cow, format, vec, vec::Vec};

use foundation_ui_traits::{Html, HtmlText};

use super::Shell;

impl Shell {
    /// Render a vertical shell container with caller-provided utility classes.
    #[must_use]
    pub fn container(
        name: impl Into<HtmlText>,
        classes: impl Into<HtmlText>,
        children: Vec<Html>,
    ) -> Html {
        let classes = classes.into();
        let mut attributes = vec![("id".into(), name.into())];
        if !classes.is_empty() {
            attributes.push(("class".into(), classes));
        }
        let mut stack = Html::view_element("Stack", attributes, false);
        stack.children = children;
        stack
    }

    /// Render a horizontal shell row with caller-provided utility classes.
    #[must_use]
    pub fn row(
        name: impl Into<HtmlText>,
        classes: impl Into<HtmlText>,
        children: Vec<Html>,
    ) -> Html {
        let classes = classes.into();
        let mut attributes = vec![
            ("id".into(), name.into()),
            ("axis".into(), "horizontal".into()),
        ];
        if !classes.is_empty() {
            attributes.push(("class".into(), classes));
        }
        let mut stack = Html::view_element("Stack", attributes, false);
        stack.children = children;
        stack
    }

    /// Render a shell section with a header node and body nodes.
    #[must_use]
    pub fn section(
        name: impl Into<HtmlText>,
        classes: impl Into<HtmlText>,
        header: Html,
        body: Vec<Html>,
    ) -> Html {
        let mut children = Vec::with_capacity(body.len() + 1);
        children.push(header);
        children.extend(body);
        Self::container(name, classes, children)
    }

    /// Render a shell pane with a header node and content node.
    #[must_use]
    pub fn pane(
        name: impl Into<HtmlText>,
        classes: impl Into<HtmlText>,
        header: Html,
        content: Html,
    ) -> Html {
        Self::container(name, classes, vec![header, content])
    }

    /// Render a shell workspace root with caller-provided utility classes and children.
    #[must_use]
    pub fn workspace(&self, classes: impl Into<Cow<'static, str>>, children: Vec<Html>) -> Html {
        let classes = classes.into();
        let full_class = if classes.is_empty() {
            Cow::Borrowed("shell")
        } else {
            Cow::Owned(format!("shell {classes}"))
        };
        Self::container(self.0.clone(), full_class, children)
    }
}
