use alloc::{borrow::Cow, vec, vec::Vec};

use foundation_ui_traits::{Html, HtmlText};

/// Entrance motion style for a modal dialog.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DialogEntrance {
    /// Slide the dialog down into view.
    #[default]
    SlideDown,
    /// Fade the dialog into view.
    Fade,
    /// Combine fade and slide motion.
    FadeSlide,
    /// Show the dialog immediately with no entrance motion.
    None,
}

/// Reusable modal behavior and presentation options for a [`Dialog`].
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DialogOptions {
    /// Render a backdrop overlay behind the modal surface.
    pub overlay: bool,
    /// Allow clicks on the backdrop overlay to dismiss the dialog.
    pub overlay_closable: bool,
    /// Show a close button in the dialog header.
    pub close_button: bool,
    /// Allow keyboard shortcuts such as Escape to dismiss the dialog.
    pub keyboard: bool,
    /// Entrance motion style used when opening the dialog.
    pub entrance: DialogEntrance,
}

impl Default for DialogOptions {
    fn default() -> Self {
        Self {
            overlay: true,
            overlay_closable: true,
            close_button: true,
            keyboard: true,
            entrance: DialogEntrance::SlideDown,
        }
    }
}

/// A named modal presentation. The host owns focus while the dialog is open.
#[derive(Clone, Debug)]
pub struct Dialog {
    name: Cow<'static, str>,
    accessibility_label: HtmlText,
    size_class: Option<Cow<'static, str>>,
    padding_class: Option<Cow<'static, str>>,
    style_class: Option<Cow<'static, str>>,
    utility_classes: Option<Cow<'static, str>>,
    overlay: Option<bool>,
    overlay_closable: Option<bool>,
    entrance: Option<DialogEntrance>,
}

impl Dialog {
    /// Set the dialog name and the label announced by the host.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        accessibility_label: impl Into<HtmlText>,
    ) -> Self {
        Self {
            name: name.into(),
            accessibility_label: accessibility_label.into(),
            size_class: None,
            padding_class: None,
            style_class: None,
            utility_classes: None,
            overlay: None,
            overlay_closable: None,
            entrance: None,
        }
    }

    /// Apply a width or size utility class to the modal container.
    #[must_use]
    pub fn with_size_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.size_class = Some(class.into());
        self
    }

    /// Apply a padding utility class to the modal container.
    #[must_use]
    pub fn with_padding_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.padding_class = Some(class.into());
        self
    }

    /// Apply a surface style utility class to the modal container.
    #[must_use]
    pub fn with_style_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.style_class = Some(class.into());
        self
    }

    /// Append caller-owned utility classes to the modal container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Configure whether the modal displays a backdrop overlay.
    #[must_use]
    pub const fn with_overlay(mut self, overlay: bool) -> Self {
        self.overlay = Some(overlay);
        self
    }

    /// Configure whether clicking the backdrop overlay dismisses the dialog.
    #[must_use]
    pub const fn with_overlay_closable(mut self, closable: bool) -> Self {
        self.overlay_closable = Some(closable);
        self
    }

    /// Select the entrance motion style for this dialog.
    #[must_use]
    pub const fn with_entrance(mut self, entrance: DialogEntrance) -> Self {
        self.entrance = Some(entrance);
        self
    }

    /// Apply overlay, backdrop dismissal, and entrance settings from [`DialogOptions`].
    #[must_use]
    pub const fn with_options(self, options: DialogOptions) -> Self {
        self.with_overlay(options.overlay)
            .with_overlay_closable(options.overlay_closable)
            .with_entrance(options.entrance)
    }

    /// Return the configured entrance motion style, if set.
    #[must_use]
    pub const fn entrance(&self) -> Option<DialogEntrance> {
        self.entrance
    }

    /// Compose a horizontal dialog header row from title and action elements.
    #[must_use]
    pub fn header(
        classes: impl Into<Cow<'static, str>>,
        items: impl IntoIterator<Item = Html>,
    ) -> Html {
        let classes = classes.into();
        let mut attributes = vec![("axis".into(), "horizontal".into())];
        if !classes.is_empty() {
            attributes.insert(0, ("class".into(), classes.into()));
        }
        let mut row = Html::view_element("Stack", attributes, false);
        row.children.extend(items);
        row
    }

    /// Compose a horizontal dialog footer row with the requested action spacing.
    #[must_use]
    pub fn footer(spacing: impl Into<HtmlText>, items: impl IntoIterator<Item = Html>) -> Html {
        let mut row = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), spacing.into()),
            ],
            false,
        );
        row.children.extend(items);
        row
    }

    /// Compose a footer bar with a leading spacer and trailing action group.
    #[must_use]
    pub fn trailing_footer(
        classes: impl Into<Cow<'static, str>>,
        spacer_class: impl Into<Cow<'static, str>>,
        spacing: impl Into<HtmlText>,
        actions: impl IntoIterator<Item = Html>,
    ) -> Html {
        let classes = classes.into();
        let spacer_class = spacer_class.into();
        let spacing = spacing.into();
        let mut spacer_attrs = Vec::new();
        if !spacer_class.is_empty() {
            spacer_attrs.push(("class".into(), spacer_class.into()));
        }
        let spacer = Html::view_element("Stack", spacer_attrs, false);
        let action_group = Self::footer(spacing.clone(), actions);
        let mut bar_attrs = vec![
            ("axis".into(), "horizontal".into()),
            ("spacing".into(), spacing),
        ];
        if !classes.is_empty() {
            bar_attrs.insert(0, ("class".into(), classes.into()));
        }
        let mut bar = Html::view_element("Stack", bar_attrs, false);
        bar.children.extend([spacer, action_group]);
        bar
    }

    /// Render the modal content. Connect dismissal to a named cancel action.
    #[must_use]
    pub fn render(&self, content: Html) -> Html {
        let mut attributes = vec![
            ("id".into(), self.name.clone().into()),
            ("a11y_label".into(), self.accessibility_label.clone()),
        ];
        let overlay_class = match self.overlay {
            Some(false) => Some("sheet-no-overlay"),
            Some(true) | None => None,
        };
        let closable_class = match self.overlay_closable {
            Some(true) => Some("sheet-overlay-closable"),
            Some(false) => Some("sheet-overlay-locked"),
            None => None,
        };
        let classes: Vec<&str> = [
            self.size_class.as_deref(),
            self.padding_class.as_deref(),
            self.style_class.as_deref(),
            overlay_class,
            closable_class,
            self.utility_classes.as_deref(),
        ]
        .into_iter()
        .flatten()
        .filter(|value| !value.is_empty())
        .collect();
        if !classes.is_empty() {
            attributes.push(("class".into(), classes.join(" ").into()));
        }
        let mut dialog = Html::view_element("Modal", attributes, false);
        dialog.children.push(content);
        dialog
    }

    /// Wrap body items in a vertical stack and render the modal container.
    #[must_use]
    pub fn render_body(
        &self,
        spacing: impl Into<HtmlText>,
        items: impl IntoIterator<Item = Html>,
    ) -> Html {
        let mut body = Html::view_element("Stack", vec![("spacing".into(), spacing.into())], false);
        body.children.extend(items);
        self.render(body)
    }

    /// Compose a named dialog body with optional header, sections, and footer.
    #[must_use]
    pub fn render_sections(
        &self,
        body_id: impl Into<Cow<'static, str>>,
        body_classes: impl Into<Cow<'static, str>>,
        spacing: impl Into<HtmlText>,
        header: Option<Html>,
        sections: impl IntoIterator<Item = Html>,
        footer: Option<Html>,
    ) -> Html {
        let body_id = body_id.into();
        let body_classes = body_classes.into();
        let mut attributes = Vec::new();
        if !body_id.is_empty() {
            attributes.push(("id".into(), body_id.into()));
        }
        if !body_classes.is_empty() {
            attributes.push(("class".into(), body_classes.into()));
        }
        attributes.extend([
            ("align".into(), "start".into()),
            ("spacing".into(), spacing.into()),
        ]);
        let mut body = Html::view_element("Stack", attributes, false);
        if let Some(header) = header {
            body.children.push(header);
        }
        body.children.extend(sections);
        if let Some(footer) = footer {
            body.children.push(footer);
        }
        self.render(body)
    }
}
