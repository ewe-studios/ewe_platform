//! Named labels and logical reading direction.

use alloc::{
    borrow::{Cow, ToOwned},
    string::String,
    vec,
};

use foundation_ui_traits::{Html, HtmlText};

use super::Button;

/// A named label. The caller can mask private text or highlight resolved text.
#[derive(Clone, Debug)]
pub struct Label {
    name: Cow<'static, str>,
    text: HtmlText,
}

impl Label {
    /// Set the stable element name and its text.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, text: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            text: text.into(),
        }
    }

    /// Render the original label with its translation information.
    #[must_use]
    pub fn render(&self) -> Html {
        text(Some(&self.name), self.text.clone(), "")
    }

    /// Mask each Unicode character before writing the view.
    #[must_use]
    pub fn render_masked(&self) -> Html {
        let masked: String = self.text.chars().map(|_| '•').collect();
        text(Some(&self.name), masked.into(), "")
    }

    /// Mark exact matches in text resolved for the active language.
    #[must_use]
    pub fn render_highlighted(&self, resolved: impl Into<Cow<'static, str>>, query: &str) -> Html {
        let resolved = resolved.into();
        if query.is_empty() || !resolved.contains(query) {
            return text(Some(&self.name), resolved.into(), "");
        }
        let mut root = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("class".into(), "label-highlighted".into()),
                ("a11y_label".into(), resolved.clone().into()),
                ("axis".into(), "horizontal".into()),
            ],
            false,
        );
        let mut start = 0;
        for (index, found) in resolved.match_indices(query) {
            if start < index {
                root.children
                    .push(text(None, resolved[start..index].to_owned().into(), ""));
            }
            root.children
                .push(text(None, found.to_owned().into(), "label-match"));
            start = index + found.len();
        }
        if start < resolved.len() {
            root.children
                .push(text(None, resolved[start..].to_owned().into(), ""));
        }
        root
    }

    /// Pair the primary label with caller-supplied secondary text.
    #[must_use]
    pub fn render_with_secondary(&self, secondary: impl Into<HtmlText>) -> Html {
        let mut group =
            Html::view_element("Stack", vec![("axis".into(), "horizontal".into())], false);
        group.children.extend([
            self.render(),
            text(None, secondary.into(), "label-secondary"),
        ]);
        group
    }
}

fn text(name: Option<&Cow<'static, str>>, value: HtmlText, class: &'static str) -> Html {
    let mut node = Html::view_element("Text", vec![], false);
    if let Some(name) = name {
        node.attributes.push(("id".into(), name.clone().into()));
    }
    if !class.is_empty() {
        node.attributes.push(("class".into(), class.into()));
    }
    node.children.push(Html {
        text: Some(value),
        ..Html::new()
    });
    node
}

/// The logical direction used for text and ordered controls.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutDirection {
    /// Start at the left.
    LeftToRight,
    /// Start at the right.
    RightToLeft,
}

impl LayoutDirection {
    /// Apply the reading direction and language to an existing view.
    #[must_use]
    pub fn apply(self, mut view: Html, language: impl Into<HtmlText>) -> Html {
        let direction = match self {
            Self::LeftToRight => "ltr",
            Self::RightToLeft => "rtl",
        };
        view.attributes
            .retain(|(name, _)| !matches!(name.name(), Some("dir" | "lang")));
        view.attributes.extend([
            ("lang".into(), language.into()),
            ("dir".into(), direction.into()),
        ]);
        view
    }
}

/// The announcement priority of a live region.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AnnouncementPriority {
    /// Wait for the current announcement to finish.
    Polite,
    /// Request an immediate announcement.
    Assertive,
}

/// A persistent named status with an explicit announcement priority.
#[derive(Clone, Debug)]
pub struct LiveRegion {
    name: Cow<'static, str>,
    priority: AnnouncementPriority,
    message: HtmlText,
}

impl LiveRegion {
    /// Create an empty live region with a stable name.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, priority: AnnouncementPriority) -> Self {
        Self {
            name: name.into(),
            priority,
            message: "".into(),
        }
    }

    /// Replace the message and report whether the region changed.
    pub fn update(&mut self, message: impl Into<HtmlText>) -> bool {
        let message = message.into();
        if self.message == message {
            return false;
        }
        self.message = message;
        true
    }

    /// Render the status with its name and priority unchanged.
    #[must_use]
    pub fn render(&self) -> Html {
        let class = match self.priority {
            AnnouncementPriority::Polite => "live-region-polite",
            AnnouncementPriority::Assertive => "live-region-assertive",
        };
        text(Some(&self.name), self.message.clone(), class)
    }
}

/// A palette available for preview or application.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ThemePalette {
    name: Cow<'static, str>,
    label: HtmlText,
    classes: Cow<'static, str>,
}

impl ThemePalette {
    /// Define the palette identity, display label, and theme utility classes.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        classes: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            classes: classes.into(),
        }
    }

    /// Return the stable palette name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// The current palette and a separate palette under preview.
#[derive(Clone, Debug)]
pub struct ThemeColors {
    current: ThemePalette,
    preview: ThemePalette,
}

impl ThemeColors {
    /// Start with the same palette in the current and preview views.
    #[must_use]
    pub fn new(initial: ThemePalette) -> Self {
        Self {
            current: initial.clone(),
            preview: initial,
        }
    }

    /// Replace the preview and leave the current palette unchanged.
    pub fn preview(&mut self, candidate: ThemePalette) {
        self.preview = candidate;
    }

    /// Return the current palette without inspecting the preview.
    #[must_use]
    pub fn current(&self) -> &ThemePalette {
        &self.current
    }

    /// Apply the preview. Return false if its palette is already current.
    pub fn apply(&mut self) -> bool {
        if self.current == self.preview {
            return false;
        }
        self.current = self.preview.clone();
        true
    }

    /// Render the palette labels, sample and named Apply button.
    #[must_use]
    pub fn render(
        &self,
        current_name: impl Into<Cow<'static, str>>,
        preview_name: impl Into<Cow<'static, str>>,
        sample: Html,
        apply: &Button,
    ) -> Html {
        let mut preview = Html::view_element(
            "Stack",
            vec![("class".into(), self.preview.classes.clone().into())],
            false,
        );
        preview.children.push(sample);
        let mut colors = Html::view_element("Stack", vec![], false);
        colors.children.extend([
            text(Some(&current_name.into()), self.current.label.clone(), ""),
            text(Some(&preview_name.into()), self.preview.label.clone(), ""),
            preview,
            apply.render(self.current != self.preview),
        ]);
        colors
    }

    /// Apply the current palette classes to an application view.
    #[must_use]
    pub fn render_current(&self, mut view: Html) -> Html {
        if let Some((_, current)) = view
            .attributes
            .iter_mut()
            .find(|(name, _)| name.name() == Some("class"))
        {
            *current = alloc::format!("{current} {}", self.current.classes).into();
        } else {
            view.attributes
                .push(("class".into(), self.current.classes.clone().into()));
        }
        view
    }
}
