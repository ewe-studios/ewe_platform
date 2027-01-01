//! Compose empty states with media, descriptions, actions, and extra content.

use alloc::{borrow::Cow, format, string::String, vec, vec::Vec};

use foundation_ui_traits::{Html, HtmlText};

use super::{named, text};
use crate::components::{visuals::Icon, Button};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum EmptyAlignment {
    #[default]
    Center,
    Leading,
}

impl EmptyAlignment {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Center => "center",
            Self::Leading => "start",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum EmptyMode {
    #[default]
    Simple,
    Rich,
}

/// An empty state panel with optional media, description, content, and extra slots.
#[derive(Clone, Debug)]
pub struct Empty {
    name: Cow<'static, str>,
    message: HtmlText,
    description: Option<HtmlText>,
    media: Option<Html>,
    action: Option<Button>,
    content: Vec<Html>,
    extra: Option<Html>,
    dashed: bool,
    alignment: EmptyAlignment,
    mode: EmptyMode,
    attach_state: bool,
    utility_classes: Option<Cow<'static, str>>,
    header_classes: Option<Cow<'static, str>>,
    title_classes: Option<Cow<'static, str>>,
    description_classes: Option<Cow<'static, str>>,
    content_classes: Option<Cow<'static, str>>,
    extra_classes: Option<Cow<'static, str>>,
}

impl Empty {
    /// Set the result name and the title message to display.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, message: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            message: message.into(),
            description: None,
            media: None,
            action: None,
            content: Vec::new(),
            extra: None,
            dashed: false,
            alignment: EmptyAlignment::Center,
            mode: EmptyMode::Simple,
            attach_state: false,
            utility_classes: None,
            header_classes: None,
            title_classes: None,
            description_classes: None,
            content_classes: None,
            extra_classes: None,
        }
    }

    /// Add the command that recovers from this empty state.
    #[must_use]
    pub fn with_action(
        mut self,
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.action = Some(Button::new(name, label, action).with_utility_classes("center-face"));
        self
    }

    /// Set the secondary explanation text below the title.
    #[must_use]
    pub fn with_description(mut self, description: impl Into<HtmlText>) -> Self {
        self.description = Some(description.into());
        self.mode = EmptyMode::Rich;
        self
    }

    /// Place caller-owned media above the title.
    #[must_use]
    pub fn with_media(mut self, media: Html) -> Self {
        self.media = Some(media);
        self.mode = EmptyMode::Rich;
        self
    }

    /// Append a content item below the header.
    #[must_use]
    pub fn with_content(mut self, item: Html) -> Self {
        self.content.push(item);
        self.mode = EmptyMode::Rich;
        self
    }

    /// Append multiple content items below the header.
    #[must_use]
    pub fn with_content_items(mut self, items: impl IntoIterator<Item = Html>) -> Self {
        self.content.extend(items);
        self.mode = EmptyMode::Rich;
        self
    }

    /// Place an extra child below the content slot.
    #[must_use]
    pub fn with_extra(mut self, extra: Html) -> Self {
        self.extra = Some(extra);
        self.mode = EmptyMode::Rich;
        self
    }

    /// Apply a dashed outline border to the panel.
    #[must_use]
    pub const fn with_dashed_border(mut self, dashed: bool) -> Self {
        self.dashed = dashed;
        self.mode = EmptyMode::Rich;
        self
    }

    /// Align header, content, and extra slots to the leading edge.
    #[must_use]
    pub const fn with_leading_aligned(mut self, leading: bool) -> Self {
        self.alignment = if leading {
            EmptyAlignment::Leading
        } else {
            EmptyAlignment::Center
        };
        self.mode = EmptyMode::Rich;
        self
    }

    /// Attach signed state to the action created by `with_action`.
    #[must_use]
    pub const fn with_action_state(mut self) -> Self {
        self.attach_state = true;
        self
    }

    /// Set utility classes on the root empty container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self.mode = EmptyMode::Rich;
        self
    }

    /// Set utility classes on the header container.
    #[must_use]
    pub fn with_header_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.header_classes = Some(classes.into());
        self.mode = EmptyMode::Rich;
        self
    }

    /// Set utility classes on the title text node.
    #[must_use]
    pub fn with_title_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.title_classes = Some(classes.into());
        self.mode = EmptyMode::Rich;
        self
    }

    /// Set utility classes on the description text node.
    #[must_use]
    pub fn with_description_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.description_classes = Some(classes.into());
        self.mode = EmptyMode::Rich;
        self
    }

    /// Set utility classes on the content container.
    #[must_use]
    pub fn with_content_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.content_classes = Some(classes.into());
        self.mode = EmptyMode::Rich;
        self
    }

    /// Set utility classes on the extra container.
    #[must_use]
    pub fn with_extra_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.extra_classes = Some(classes.into());
        self.mode = EmptyMode::Rich;
        self
    }

    /// Build a rounded icon tile for empty state headers.
    #[must_use]
    pub fn icon_tile(
        tile_id: impl Into<Cow<'static, str>>,
        icon_id: impl Into<Cow<'static, str>>,
        source: impl Into<HtmlText>,
        label: impl Into<HtmlText>,
        tile_classes: impl Into<Cow<'static, str>>,
        icon_classes: impl Into<Cow<'static, str>>,
    ) -> Html {
        let mut icon = Icon::new(icon_id, label)
            .with_utility_classes(icon_classes)
            .render(source);
        icon.attributes.push(("width".into(), "16".into()));
        icon.attributes.push(("height".into(), "16".into()));

        let mut tile = Html::view_element(
            "Stack",
            vec![
                ("id".into(), tile_id.into().into()),
                ("align".into(), "center".into()),
                ("class".into(), tile_classes.into().into()),
            ],
            false,
        );
        tile.children.push(icon);
        tile
    }

    /// Render the empty state and its optional slots.
    #[must_use]
    pub fn render(&self) -> Html {
        if self.mode == EmptyMode::Simple {
            return self.render_simple();
        }

        let align = self.alignment.as_str();
        let mut root_classes = String::from("kit-empty");
        if self.dashed {
            root_classes.push_str(" kit-empty-dashed");
        }
        if self.alignment == EmptyAlignment::Leading {
            root_classes.push_str(" kit-empty-leading");
        }
        if let Some(extra) = self.utility_classes.as_deref().filter(|s| !s.is_empty()) {
            root_classes.push(' ');
            root_classes.push_str(extra);
        }

        let mut root = named("Stack", self.name.clone(), Some(self.message.clone()));
        root.attributes.push(("class".into(), root_classes.into()));
        root.attributes.push(("align".into(), align.into()));
        root.children.push(self.render_header(align));
        if let Some(content) = self.render_content(align) {
            root.children.push(content);
        }
        if let Some(extra) = self.render_extra(align) {
            root.children.push(extra);
        }
        root
    }

    fn render_simple(&self) -> Html {
        let mut group = named("Stack", self.name.clone(), Some(self.message.clone()));
        group.children.push(text(self.message.clone()));
        if let Some(button) = self.render_action_button() {
            group.children.push(button);
        }
        group
    }

    fn render_action_button(&self) -> Option<Html> {
        let action = self.action.as_ref()?;
        let button = if self.attach_state {
            action.clone().with_action_state()
        } else {
            action.clone()
        };
        Some(button.render(true))
    }

    fn render_header(&self, align: &'static str) -> Html {
        let header_class = self
            .header_classes
            .clone()
            .unwrap_or(Cow::Borrowed("kit-empty-header"));
        let mut header = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-header", self.name).into()),
                ("align".into(), align.into()),
                ("class".into(), header_class.into()),
            ],
            false,
        );
        if let Some(media) = &self.media {
            header.children.push(media.clone());
        }

        let mut title = text(self.message.clone());
        title
            .attributes
            .push(("id".into(), format!("{}-title", self.name).into()));
        title.attributes.push((
            "class".into(),
            self.title_classes
                .clone()
                .unwrap_or(Cow::Borrowed("kit-empty-title"))
                .into(),
        ));
        header.children.push(title);

        if let Some(desc_text) = &self.description {
            let mut desc = text(desc_text.clone());
            desc.attributes
                .push(("id".into(), format!("{}-description", self.name).into()));
            desc.attributes.push((
                "class".into(),
                self.description_classes
                    .clone()
                    .unwrap_or(Cow::Borrowed("kit-empty-description"))
                    .into(),
            ));
            header.children.push(desc);
        }
        header
    }

    fn render_content(&self, align: &'static str) -> Option<Html> {
        let mut items = self.content.clone();
        if let Some(button) = self.render_action_button() {
            items.push(button);
        }
        if items.is_empty() {
            return None;
        }
        let content_class = self
            .content_classes
            .clone()
            .unwrap_or(Cow::Borrowed("kit-empty-content"));
        let mut content = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-content", self.name).into()),
                ("align".into(), align.into()),
                ("class".into(), content_class.into()),
            ],
            false,
        );
        content.children.extend(items);
        Some(content)
    }

    fn render_extra(&self, align: &'static str) -> Option<Html> {
        let extra = self.extra.as_ref()?;
        let extra_class = self
            .extra_classes
            .clone()
            .unwrap_or(Cow::Borrowed("kit-empty-extra"));
        let mut slot = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-extra", self.name).into()),
                ("align".into(), align.into()),
                ("class".into(), extra_class.into()),
            ],
            false,
        );
        slot.children.push(extra.clone());
        Some(slot)
    }
}
