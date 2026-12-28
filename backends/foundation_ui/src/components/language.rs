//! Named labels and logical reading direction.

use alloc::{
    borrow::{Cow, ToOwned},
    string::String,
    vec,
    vec::Vec,
};
use core::ops::Range;

use foundation_ui_traits::{Html, HtmlText};

use super::Button;

pub mod theme_colors;
pub use theme_colors::{
    category_slug, checkerboard_surface, color_swatch_surface, format_truncated_hex,
    rounded_channel_bytes, FilteredThemeGroup, RgbaColor, ThemeColorCatalog, ThemeColorEntry,
    ThemeColorSpec, BUILTIN_THEMES, THEME_CATEGORIES,
};

/// Logical text alignment for a label inside its layout container.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LabelAlignment {
    /// Align text to the logical start edge.
    #[default]
    Start,
    /// Center text horizontally.
    Center,
    /// Align text to the logical end edge.
    End,
}

impl LabelAlignment {
    const fn class(self) -> &'static str {
        match self {
            Self::Start => "",
            Self::Center => "label-align-center",
            Self::End => "label-align-end",
        }
    }
}

/// A named label. The caller can mask private text or highlight resolved text.
#[derive(Clone, Debug)]
pub struct Label {
    name: Cow<'static, str>,
    text: HtmlText,
    alignment: LabelAlignment,
    utility_classes: Cow<'static, str>,
    secondary_classes: Cow<'static, str>,
    match_classes: Cow<'static, str>,
    secondary_name: Option<Cow<'static, str>>,
}

impl Label {
    /// Set the stable element name and its text.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, text: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            text: text.into(),
            alignment: LabelAlignment::Start,
            utility_classes: Cow::Borrowed(""),
            secondary_classes: Cow::Borrowed("label-secondary"),
            match_classes: Cow::Borrowed("label-match"),
            secondary_name: None,
        }
    }

    /// Set the logical alignment class for the rendered label.
    #[must_use]
    pub const fn with_alignment(mut self, alignment: LabelAlignment) -> Self {
        self.alignment = alignment;
        self
    }

    /// Append caller-owned utility classes to the rendered label.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = classes.into();
        self
    }

    /// Append caller-owned utility classes to the secondary text span.
    #[must_use]
    pub fn with_secondary_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        let extra = classes.into();
        if !extra.is_empty() {
            self.secondary_classes = alloc::format!("label-secondary {extra}").into();
        }
        self
    }

    /// Append caller-owned utility classes to each highlighted match span.
    #[must_use]
    pub fn with_match_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        let extra = classes.into();
        if !extra.is_empty() {
            self.match_classes = alloc::format!("label-match {extra}").into();
        }
        self
    }

    /// Assign an explicit identifier to the secondary text node when paired.
    #[must_use]
    pub fn with_secondary_name(mut self, name: impl Into<Cow<'static, str>>) -> Self {
        self.secondary_name = Some(name.into());
        self
    }

    /// Compute UTF-8 byte ranges matching `query` inside `text` without case sensitivity.
    /// When `prefix_match` is true, only a match starting at byte 0 qualifies.
    #[must_use]
    pub fn match_ranges(text: &str, query: &str, prefix_match: bool) -> Vec<Range<usize>> {
        let query_lower = query.to_lowercase();
        if query_lower.is_empty() {
            return Vec::new();
        }
        let (lower, offsets) = lowercase_with_offsets(text);
        if prefix_match {
            if lower.starts_with(&query_lower) {
                if let Some(last) = offsets.get(query_lower.len() - 1) {
                    return core::iter::once(0..last.end).collect();
                }
            }
            return Vec::new();
        }
        let mut ranges = Vec::new();
        let mut search_start = 0;
        while search_start < lower.len() {
            let Some(pos) = lower[search_start..].find(&query_lower) else {
                break;
            };
            let start = search_start + pos;
            let end = start + query_lower.len();
            if let (Some(first), Some(last)) = (offsets.get(start), offsets.get(end - 1)) {
                ranges.push(first.start..last.end);
            }
            search_start = end.max(start + 1);
            while search_start < lower.len()
                && offsets.get(search_start) == offsets.get(search_start - 1)
            {
                search_start += 1;
            }
        }
        ranges
    }

    fn merged_classes(&self, base: &str) -> String {
        let mut classes = String::new();
        for part in [base, self.alignment.class(), self.utility_classes.as_ref()] {
            if !part.is_empty() {
                if !classes.is_empty() {
                    classes.push(' ');
                }
                classes.push_str(part);
            }
        }
        classes
    }

    /// Render the original label with its translation information.
    #[must_use]
    pub fn render(&self) -> Html {
        let classes = self.merged_classes("");
        text(Some(&self.name), self.text.clone(), &classes)
    }

    /// Mask each Unicode character before writing the view.
    #[must_use]
    pub fn render_masked(&self) -> Html {
        let masked: String = self.text.chars().map(|_| '•').collect();
        let classes = self.merged_classes("");
        text(Some(&self.name), masked.into(), &classes)
    }

    /// Mark exact matches in text resolved for the active language.
    #[must_use]
    pub fn render_highlighted(&self, resolved: impl Into<Cow<'static, str>>, query: &str) -> Html {
        self.render_highlighted_with_options(resolved, query, false)
    }

    /// Mark matches in `resolved`, optionally restricting highlights to prefix matches.
    #[must_use]
    pub fn render_highlighted_with_options(
        &self,
        resolved: impl Into<Cow<'static, str>>,
        query: &str,
        prefix_match: bool,
    ) -> Html {
        let resolved = resolved.into();
        let ranges = Self::match_ranges(&resolved, query, prefix_match);
        if ranges.is_empty() {
            let classes = self.merged_classes("");
            return text(Some(&self.name), resolved.into(), &classes);
        }
        let classes = self.merged_classes("label-highlighted");
        let mut root = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("class".into(), classes.into()),
                ("a11y_label".into(), resolved.clone().into()),
                ("axis".into(), "horizontal".into()),
            ],
            false,
        );
        let mut start = 0;
        for range in ranges {
            if start < range.start {
                root.children
                    .push(text(None, resolved[start..range.start].to_owned().into(), ""));
            }
            root.children.push(text(
                None,
                resolved[range.clone()].to_owned().into(),
                &self.match_classes,
            ));
            start = range.end;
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
        let classes = self.merged_classes("");
        let primary = text(Some(&self.name), self.text.clone(), &classes);
        let secondary_node = text(
            self.secondary_name.as_ref(),
            secondary.into(),
            &self.secondary_classes,
        );
        let mut group = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("spacing".into(), "4".into()),
            ],
            false,
        );
        group.children.extend([primary, secondary_node]);
        group
    }
}

fn lowercase_with_offsets(text: &str) -> (String, Vec<Range<usize>>) {
    let lower = text.to_lowercase();
    let mut offsets = Vec::with_capacity(lower.len());
    for (start, ch) in text.char_indices() {
        let range = start..start + ch.len_utf8();
        for lower_ch in ch.to_lowercase() {
            for _ in 0..lower_ch.len_utf8() {
                offsets.push(range.clone());
            }
        }
    }
    (lower, offsets)
}

fn text(name: Option<&Cow<'static, str>>, value: HtmlText, class: &str) -> Html {
    let mut node = Html::view_element("Text", vec![], false);
    if let Some(name) = name {
        node.attributes.push(("id".into(), name.clone().into()));
    }
    if !class.is_empty() {
        node.attributes
            .push(("class".into(), class.to_owned().into()));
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
    /// Return true when the reading direction runs right to left.
    #[must_use]
    pub const fn is_rtl(self) -> bool {
        matches!(self, Self::RightToLeft)
    }

    /// Return the HTML direction attribute string (`"ltr"` or `"rtl"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LeftToRight => "ltr",
            Self::RightToLeft => "rtl",
        }
    }

    /// Toggle between left-to-right and right-to-left.
    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::LeftToRight => Self::RightToLeft,
            Self::RightToLeft => Self::LeftToRight,
        }
    }

    /// Return the readable status label for the current direction.
    #[must_use]
    pub const fn status_label(self) -> &'static str {
        match self {
            Self::LeftToRight => "Left to right",
            Self::RightToLeft => "Right to left",
        }
    }

    /// Return the button label offering the opposite direction.
    #[must_use]
    pub const fn toggle_button_label(self) -> &'static str {
        match self {
            Self::LeftToRight => "Switch to Right to Left",
            Self::RightToLeft => "Switch to Left to Right",
        }
    }

    /// Apply the reading direction and language to an existing view.
    #[must_use]
    pub fn apply(self, mut view: Html, language: impl Into<HtmlText>) -> Html {
        let direction = self.as_str();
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
    utility_classes: Cow<'static, str>,
    announcements: Vec<HtmlText>,
}

impl LiveRegion {
    /// Create an empty live region with a stable name.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, priority: AnnouncementPriority) -> Self {
        Self {
            name: name.into(),
            priority,
            message: "".into(),
            utility_classes: Cow::Borrowed(""),
            announcements: Vec::new(),
        }
    }

    /// Seed the initial displayed text without queuing a spoken announcement.
    #[must_use]
    pub fn with_initial_message(mut self, message: impl Into<HtmlText>) -> Self {
        self.message = message.into();
        self
    }

    /// Append caller-owned utility classes after the live region priority class.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = classes.into();
        self
    }

    /// Replace caller-owned utility classes after creation.
    pub fn set_utility_classes(&mut self, classes: impl Into<Cow<'static, str>>) {
        self.utility_classes = classes.into();
    }

    /// Return the current displayed message.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Return the announcement priority.
    #[must_use]
    pub const fn priority(&self) -> AnnouncementPriority {
        self.priority
    }

    /// Return all emitted announcements in chronological order.
    #[must_use]
    pub fn announcements(&self) -> &[HtmlText] {
        &self.announcements
    }

    /// Return the total count of emitted announcements.
    #[must_use]
    pub fn announcement_count(&self) -> usize {
        self.announcements.len()
    }

    /// Replace the message and report whether the region changed.
    /// Clearing to an empty message updates silently without queuing an announcement.
    pub fn update(&mut self, message: impl Into<HtmlText>) -> bool {
        let message = message.into();
        if self.message == message {
            return false;
        }
        if !message.is_empty() {
            self.announcements.push(message.clone());
        }
        self.message = message;
        true
    }

    /// Clear the status silently without queuing an announcement.
    pub fn clear_silently(&mut self) -> bool {
        self.update("")
    }

    /// Render the status with its name and priority unchanged.
    #[must_use]
    pub fn render(&self) -> Html {
        let priority_class = match self.priority {
            AnnouncementPriority::Polite => "live-region-polite",
            AnnouncementPriority::Assertive => "live-region-assertive",
        };
        let classes = if self.utility_classes.is_empty() {
            Cow::Borrowed(priority_class)
        } else {
            Cow::Owned(alloc::format!("{priority_class} {}", self.utility_classes))
        };
        text(Some(&self.name), self.message.clone(), &classes)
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
