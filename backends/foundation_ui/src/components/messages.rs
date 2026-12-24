//! Named message content, attachment actions, and document state.

use alloc::{
    borrow::Cow,
    boxed::Box,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::ops::Range;

use foundation_ui_traits::{Html, HtmlText};

use super::{
    collections::{named, scroll_rows, text},
    navigation::{Collapsible, CollapsibleTriggerPlacement},
    overlays::Tooltip,
    visuals::Icon,
    Button, TextInput, Textarea,
};
use crate::shared::attachment::{AttachmentAttempt, AttachmentRetry, AttachmentStatus};

/// Visual size scale for a file attachment chip.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AttachmentSize {
    /// Extra-small chip geometry.
    XSmall,
    /// Small chip geometry.
    Small,
    /// Standard chip geometry.
    #[default]
    Medium,
    /// Large chip geometry.
    Large,
}

impl AttachmentSize {
    const fn token(self) -> &'static str {
        match self {
            Self::XSmall => "xsmall",
            Self::Small => "small",
            Self::Medium => "medium",
            Self::Large => "large",
        }
    }

    const fn icon_dimension(self) -> &'static str {
        match self {
            Self::XSmall => "14",
            Self::Small => "16",
            Self::Medium => "20",
            Self::Large => "24",
        }
    }
}

/// Visual transfer state for a Kit attachment card.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AttachmentState {
    /// Ready attachment with default media or file icon.
    #[default]
    Ready,
    /// Queued attachment awaiting upload start.
    Pending,
    /// Active upload with an optional completion percentage (0 to 100).
    Uploading(Option<u8>),
    /// Post-upload processing state.
    Processing,
    /// Completed upload state.
    Complete,
    /// Recoverable transfer failure.
    Failed,
    /// Rejected attachment that cannot be sent.
    Rejected,
}

/// Icon asset sources used by Kit attachment cards.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AttachmentIcons {
    /// Close icon for the remove action.
    pub close: Cow<'static, str>,
    /// Retry icon for failed attachments.
    pub retry: Cow<'static, str>,
    /// Rejected indicator icon.
    pub rejected: Cow<'static, str>,
    /// Indeterminate spinner icon.
    pub spinner: Cow<'static, str>,
    /// Complete checkmark icon.
    pub complete: Cow<'static, str>,
    /// Default file document icon.
    pub file: Cow<'static, str>,
}

impl AttachmentIcons {
    /// Build standard icon paths under the given asset directory prefix.
    #[must_use]
    pub fn from_root(root: &str) -> Self {
        let root = root.trim_end_matches('/');
        Self {
            close: format!("{root}/close.svg").into(),
            retry: format!("{root}/refresh-cw.svg").into(),
            rejected: format!("{root}/ban.svg").into(),
            spinner: format!("{root}/spinner.svg").into(),
            complete: format!("{root}/circle-check.svg").into(),
            file: format!("{root}/file-text.svg").into(),
        }
    }
}

impl Default for AttachmentIcons {
    fn default() -> Self {
        Self {
            close: Cow::Borrowed("/explorer-media/close.svg"),
            retry: Cow::Borrowed("/explorer-media/refresh-cw.svg"),
            rejected: Cow::Borrowed("/explorer-media/ban.svg"),
            spinner: Cow::Borrowed("/explorer-media/spinner.svg"),
            complete: Cow::Borrowed("/explorer-media/circle-check.svg"),
            file: Cow::Borrowed("/explorer-media/file-text.svg"),
        }
    }
}

#[derive(Clone, Debug)]
enum AttachmentKind {
    ImageTile {
        source: HtmlText,
    },
    FileChip {
        description: HtmlText,
        size: AttachmentSize,
    },
    PreviewCard {
        source: HtmlText,
        description: HtmlText,
    },
}

#[derive(Clone, Debug)]
struct AttachmentCard {
    kind: AttachmentKind,
    presentation: AttachmentState,
    remove_button: Option<Button>,
    retry_button: Option<Button>,
    retry_link: Option<Button>,
    open_button: Option<Button>,
    press_action: Option<(Cow<'static, str>, HtmlText)>,
    tooltip: Option<HtmlText>,
    shimmer_title: bool,
    overlay: Option<Box<Html>>,
    media_class: Option<Cow<'static, str>>,
    card_class: Option<Cow<'static, str>>,
    icons: AttachmentIcons,
}

/// One named attachment with separate retry and remove actions.
#[derive(Clone, Debug)]
pub struct Attachment {
    name: Cow<'static, str>,
    file: HtmlText,
    retry: Button,
    remove: Button,
    state: AttachmentRetry,
    card: Option<AttachmentCard>,
}

impl Attachment {
    /// Create a failed attachment that the user can retry or remove.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        file: impl Into<HtmlText>,
        retry_label: impl Into<HtmlText>,
        remove_label: impl Into<HtmlText>,
        retry_action: impl Into<Cow<'static, str>>,
        remove_action: impl Into<Cow<'static, str>>,
    ) -> Self {
        let name = name.into();
        Self {
            file: file.into(),
            retry: Button::new(format!("{name}-retry"), retry_label, retry_action),
            remove: Button::new(format!("{name}-remove"), remove_label, remove_action),
            name,
            state: AttachmentRetry::default(),
            card: None,
        }
    }

    /// Create a square image tile attachment card.
    #[must_use]
    pub fn tile(name: impl Into<Cow<'static, str>>, source: impl Into<HtmlText>) -> Self {
        Self::with_card(
            name.into(),
            "".into(),
            AttachmentKind::ImageTile {
                source: source.into(),
            },
        )
    }

    /// Create a horizontal file chip attachment card.
    #[must_use]
    pub fn file(
        name: impl Into<Cow<'static, str>>,
        title: impl Into<HtmlText>,
        description: impl Into<HtmlText>,
    ) -> Self {
        Self::with_card(
            name.into(),
            title.into(),
            AttachmentKind::FileChip {
                description: description.into(),
                size: AttachmentSize::Medium,
            },
        )
    }

    /// Create a vertical preview attachment card.
    #[must_use]
    pub fn preview(
        name: impl Into<Cow<'static, str>>,
        source: impl Into<HtmlText>,
        title: impl Into<HtmlText>,
        description: impl Into<HtmlText>,
    ) -> Self {
        Self::with_card(
            name.into(),
            title.into(),
            AttachmentKind::PreviewCard {
                source: source.into(),
                description: description.into(),
            },
        )
    }

    fn with_card(name: Cow<'static, str>, file: HtmlText, kind: AttachmentKind) -> Self {
        let retry = Button::passive(format!("{name}-retry"), "Retry");
        let remove = Button::passive(format!("{name}-remove"), "Remove");
        Self {
            name,
            file,
            retry,
            remove,
            state: AttachmentRetry::default(),
            card: Some(AttachmentCard {
                kind,
                presentation: AttachmentState::Ready,
                remove_button: None,
                retry_button: None,
                retry_link: None,
                open_button: None,
                press_action: None,
                tooltip: None,
                shimmer_title: false,
                overlay: None,
                media_class: None,
                card_class: None,
                icons: AttachmentIcons::default(),
            }),
        }
    }

    /// Set the geometry size scale for a file chip card.
    #[must_use]
    pub fn with_size(mut self, size: AttachmentSize) -> Self {
        if let Some(card) = &mut self.card {
            if let AttachmentKind::FileChip { size: current, .. } = &mut card.kind {
                *current = size;
            }
        }
        self
    }

    /// Set the visual transfer state for a Kit attachment card.
    #[must_use]
    pub fn with_state(mut self, state: AttachmentState) -> Self {
        if let Some(card) = &mut self.card {
            card.presentation = state;
        }
        self
    }

    /// Enable the hover remove button on a Kit attachment card.
    #[must_use]
    pub fn with_remove_action(mut self, button: Button) -> Self {
        if let Some(card) = &mut self.card {
            card.remove_button = Some(button);
        }
        self
    }

    /// Set the retry button shown inside a failed tile or file chip.
    #[must_use]
    pub fn with_retry_action(mut self, button: Button) -> Self {
        if let Some(card) = &mut self.card {
            card.retry_button = Some(button);
        }
        self
    }

    /// Set the inline retry link shown next to the description on a failed file chip.
    #[must_use]
    pub fn with_retry_link(mut self, button: Button) -> Self {
        if let Some(card) = &mut self.card {
            card.retry_link = Some(button);
        }
        self
    }

    /// Set the open action button rendered on a preview card.
    #[must_use]
    pub fn with_open_action(mut self, button: Button) -> Self {
        if let Some(card) = &mut self.card {
            card.open_button = Some(button);
        }
        self
    }

    /// Make a preview card pressable with the given action reference and payload value.
    #[must_use]
    pub fn with_press_action(
        mut self,
        action: impl Into<Cow<'static, str>>,
        value: impl Into<HtmlText>,
    ) -> Self {
        if let Some(card) = &mut self.card {
            card.press_action = Some((action.into(), value.into()));
        }
        self
    }

    /// Attach a hover tooltip to a removable Kit attachment card.
    #[must_use]
    pub fn with_tooltip(mut self, tooltip: impl Into<HtmlText>) -> Self {
        if let Some(card) = &mut self.card {
            card.tooltip = Some(tooltip.into());
        }
        self
    }

    /// Toggle the animated shimmer style on the attachment title.
    #[must_use]
    pub fn with_shimmer_title(mut self, shimmer: bool) -> Self {
        if let Some(card) = &mut self.card {
            card.shimmer_title = shimmer;
        }
        self
    }

    /// Set custom overlay content painted over an image tile preview.
    #[must_use]
    pub fn with_overlay(mut self, overlay: Html) -> Self {
        if let Some(card) = &mut self.card {
            card.overlay = Some(Box::new(overlay));
        }
        self
    }

    /// Override the media container tint class on a file chip.
    #[must_use]
    pub fn with_media_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        if let Some(card) = &mut self.card {
            card.media_class = Some(class.into());
        }
        self
    }

    /// Append a custom variant class to the card surface.
    #[must_use]
    pub fn with_card_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        if let Some(card) = &mut self.card {
            card.card_class = Some(class.into());
        }
        self
    }

    /// Override the icon asset paths used by a Kit attachment card.
    #[must_use]
    pub fn with_icons(mut self, icons: AttachmentIcons) -> Self {
        if let Some(card) = &mut self.card {
            card.icons = icons;
        }
        self
    }

    /// Start one retry and return its identity.
    pub fn retry(&mut self) -> Option<AttachmentAttempt> {
        self.state.retry()
    }

    /// Resolve the current attempt. Existing or removed files ignore late results.
    pub fn complete(&mut self, attempt: AttachmentAttempt, succeeded: bool) -> bool {
        self.state.complete(attempt, succeeded)
    }

    /// Remove this attachment and invalidate its active attempt.
    pub fn remove(&mut self) {
        self.state.remove();
    }

    /// Return the current transfer status.
    #[must_use]
    pub const fn status(&self) -> AttachmentStatus {
        self.state.status()
    }

    /// Render the Kit attachment card view when configured, or fall back to the basic view.
    #[must_use]
    pub fn render_card(&self) -> Html {
        if let Some(card) = &self.card {
            return self.render_kit_card(card);
        }
        self.render().unwrap_or_default()
    }

    /// Render the file and available actions. Removed files have no view.
    #[must_use]
    pub fn render(&self) -> Option<Html> {
        let status = self.status();
        if status == AttachmentStatus::Removed {
            return None;
        }
        if let Some(card) = &self.card {
            return Some(self.render_kit_card(card));
        }
        let mut group = named("Stack", self.name.clone(), Some(self.file.clone()));
        group.children.push(text(self.file.clone()));
        if status != AttachmentStatus::Attached {
            group
                .children
                .push(self.retry.render(status == AttachmentStatus::Failed));
        }
        group.children.push(self.remove.render(true));
        Some(group)
    }

    fn render_kit_card(&self, card: &AttachmentCard) -> Html {
        match &card.kind {
            AttachmentKind::ImageTile { source } => self.render_tile(card, source),
            AttachmentKind::FileChip { description, size } => {
                self.render_chip(card, description, *size)
            }
            AttachmentKind::PreviewCard {
                source,
                description,
            } => self.render_preview(card, source, description),
        }
    }

    fn render_tile(&self, card: &AttachmentCard, source: &HtmlText) -> Html {
        let media = Self::artwork(&self.name, source, "56");
        let layer = match card.presentation {
            AttachmentState::Uploading(Some(progress)) => Some((
                "att-layer att-upload",
                Self::ring(&self.name, "att-white", progress),
            )),
            AttachmentState::Failed => card.retry_button.as_ref().map(|button| {
                (
                    "att-layer att-failure",
                    Self::retry_control(button, card.icons.retry.clone(), true),
                )
            }),
            AttachmentState::Rejected => Some((
                "att-layer att-failure",
                Self::icon(
                    format!("{}-icon", self.name),
                    card.icons.rejected.clone(),
                    "20",
                    "att-white",
                ),
            )),
            _ => card
                .overlay
                .as_ref()
                .map(|item| ("att-layer", (**item).clone())),
        };
        let mut tile = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("class".into(), "att-tile".into()),
            ],
            false,
        );
        tile.children.push(media);
        if let Some((class, item)) = layer {
            let mut overlay = Html::view_element(
                "Stack",
                vec![
                    ("class".into(), class.into()),
                    ("align".into(), "center".into()),
                ],
                false,
            );
            overlay.children.push(item);
            tile.children.push(overlay);
        }
        self.wrap_removable(card, tile)
    }

    fn render_chip(
        &self,
        card: &AttachmentCard,
        description: &HtmlText,
        size: AttachmentSize,
    ) -> Html {
        let size_token = size.token();
        let symbol = format!("{}-icon", self.name);
        let content = match card.presentation {
            AttachmentState::Uploading(Some(progress)) => {
                Self::ring(&self.name, "att-ink", progress)
            }
            AttachmentState::Uploading(None) | AttachmentState::Processing => Self::icon(
                symbol,
                card.icons.spinner.clone(),
                "20",
                "spinner-ring att-ink",
            ),
            AttachmentState::Failed => card.retry_button.as_ref().map_or_else(
                || Self::icon(symbol, card.icons.retry.clone(), "20", "att-error"),
                |button| Self::retry_control(button, card.icons.retry.clone(), false),
            ),
            AttachmentState::Rejected => {
                Self::icon(symbol, card.icons.rejected.clone(), "20", "att-error")
            }
            AttachmentState::Complete => {
                Self::icon(symbol, card.icons.complete.clone(), "20", "att-success")
            }
            AttachmentState::Ready | AttachmentState::Pending => Self::icon(
                symbol,
                card.icons.file.clone(),
                size.icon_dimension(),
                "att-ink",
            ),
        };
        let tint = card.media_class.as_deref().unwrap_or("att-subtle");
        let mut media_box = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{}-media", self.name).into()),
                (
                    "class".into(),
                    format!("att-media att-media-{size_token} {tint}").into(),
                ),
                ("align".into(), "center".into()),
            ],
            false,
        );
        media_box.children.push(content);
        let copy = self.render_metadata(card, description, size_token, "att-content");
        let state_variant = match card.presentation {
            AttachmentState::Pending => "att-pending",
            AttachmentState::Failed | AttachmentState::Rejected => "att-invalid",
            _ => "",
        };
        let variant = match (card.card_class.as_deref(), state_variant) {
            (Some(custom), "") => Cow::Borrowed(custom),
            (Some(custom), state) => Cow::Owned(format!("{custom} {state}")),
            (None, state) => Cow::Borrowed(state),
        };
        let mut chip = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                (
                    "class".into(),
                    format!("att-file att-file-{size_token} {variant}").into(),
                ),
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
            ],
            false,
        );
        chip.children.push(media_box);
        chip.children.push(copy);
        if matches!(card.presentation, AttachmentState::Uploading(Some(_))) {
            chip.children.push(Html::view_element(
                "Stack",
                vec![
                    ("id".into(), format!("{}-bar", self.name).into()),
                    ("class".into(), "att-bar".into()),
                ],
                false,
            ));
        }
        self.wrap_removable(card, chip)
    }

    fn render_preview(
        &self,
        card: &AttachmentCard,
        source: &HtmlText,
        description: &HtmlText,
    ) -> Html {
        let media = Self::artwork(&self.name, source, "102");
        let copy = self.render_metadata(card, description, "medium", "att-wide");
        let mut attributes = vec![
            ("id".into(), self.name.clone().into()),
            ("class".into(), "pressable att-preview".into()),
            ("spacing".into(), "10".into()),
        ];
        if let Some((action, value)) = &card.press_action {
            attributes.push(("value".into(), value.clone()));
            attributes.push(("ewe:on:tap".into(), action.clone().into()));
        }
        let mut preview = Html::view_element("Stack", attributes, false);
        preview.children.push(media);
        preview.children.push(copy);
        if let Some(open) = &card.open_button {
            preview.children.push(
                open.clone()
                    .append_class("att-button att-open")
                    .render(true),
            );
        }
        preview
    }

    fn render_metadata(
        &self,
        card: &AttachmentCard,
        description: &HtmlText,
        size: &str,
        container_class: &'static str,
    ) -> Html {
        let shimmer = if card.shimmer_title {
            "shimmer shimmer-running att-shimmer"
        } else {
            ""
        };
        let mut title = text(self.file.clone());
        title.attributes.extend([
            ("id".into(), format!("{}-title", self.name).into()),
            (
                "class".into(),
                format!("att-line att-ink att-title-{size} {shimmer}").into(),
            ),
        ]);
        let color = if matches!(
            card.presentation,
            AttachmentState::Failed | AttachmentState::Rejected
        ) {
            "att-error"
        } else {
            "att-muted"
        };
        let mut detail = text(description.clone());
        detail.attributes.extend([
            ("id".into(), format!("{}-description", self.name).into()),
            (
                "class".into(),
                format!("att-line att-detail-{size} {color}").into(),
            ),
        ]);
        let detail = if let Some(link) = &card.retry_link {
            let mut sep = text("·".into());
            sep.attributes.push(("class".into(), "att-error".into()));
            let mut row = Html::view_element(
                "Stack",
                vec![
                    ("axis".into(), "horizontal".into()),
                    ("align".into(), "center".into()),
                    ("spacing".into(), "4".into()),
                ],
                false,
            );
            row.children.extend([
                detail,
                sep,
                link.clone()
                    .append_class("att-button att-error att-link")
                    .render(true),
            ]);
            row
        } else {
            detail
        };
        let mut block = Html::view_element(
            "Stack",
            vec![
                ("class".into(), container_class.into()),
                ("spacing".into(), "2".into()),
            ],
            false,
        );
        block.children.extend([title, detail]);
        block
    }

    fn wrap_removable(&self, card: &AttachmentCard, surface: Html) -> Html {
        let Some(remove) = &card.remove_button else {
            return surface;
        };
        let cross = Self::icon(
            format!("{}-icon", remove.name()),
            card.icons.close.clone(),
            "10",
            "att-ink",
        );
        let remove_node = remove
            .clone()
            .append_class("att-button att-remove")
            .render_with_content(cross, true);
        let mut anchor = Html::view_element(
            "Stack",
            vec![("class".into(), "hover-only att-remove-anchor".into())],
            false,
        );
        anchor.children.push(remove_node);
        let mut wrapper = Html::view_element(
            "Stack",
            vec![("class".into(), "hover-group att-wrapper".into())],
            false,
        );
        wrapper.children.extend([surface, anchor]);
        if let Some(tip_text) = &card.tooltip {
            let mut tip = text(tip_text.clone());
            tip.attributes.extend([
                ("id".into(), format!("{}-tooltip", self.name).into()),
                ("class".into(), "hover-tooltip att-tooltip".into()),
            ]);
            wrapper.children.push(tip);
        }
        wrapper
    }

    fn artwork(name: &str, source: &HtmlText, size: &'static str) -> Html {
        Html::view_element(
            "Image",
            vec![
                ("id".into(), format!("{name}-media").into()),
                ("source".into(), source.clone()),
                ("class".into(), "att-cover".into()),
                ("width".into(), size.into()),
                ("height".into(), size.into()),
            ],
            false,
        )
    }

    fn icon(id: String, source: Cow<'static, str>, size: &'static str, class: &str) -> Html {
        let mut node = Icon::new(id, "")
            .with_utility_classes(format!("icon-tint {class}"))
            .render(source);
        node.attributes.extend([
            ("width".into(), size.into()),
            ("height".into(), size.into()),
        ]);
        node
    }

    fn ring(name: &str, style: &str, progress: u8) -> Html {
        Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{name}-ring").into()),
                (
                    "class".into(),
                    format!("progress-ring att-ring {style}").into(),
                ),
                ("value".into(), progress.to_string().into()),
            ],
            false,
        )
    }

    fn retry_control(button: &Button, icon_source: Cow<'static, str>, image: bool) -> Html {
        let size = if image { "12" } else { "20" };
        let class = if image {
            "att-button att-retry-image"
        } else {
            "att-button att-retry-file"
        };
        let arrow = Self::icon(
            format!("{}-icon", button.name()),
            icon_source,
            size,
            "att-error",
        );
        button
            .clone()
            .append_class(class)
            .render_with_content(arrow, true)
    }
}

/// Horizontal alignment of a chat bubble inside a message column.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BubbleAlignment {
    /// Align the bubble to the incoming edge.
    #[default]
    Incoming,
    /// Align the bubble to the outgoing edge.
    Outgoing,
}

/// Edge placement for a reaction badge attached to a bubble.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BubbleReactionEdge {
    /// Place the reaction badge on the top-start edge.
    Top,
    /// Place the reaction badge on the bottom-end edge.
    #[default]
    Bottom,
}

impl BubbleReactionEdge {
    const fn class(self) -> &'static str {
        match self {
            Self::Top => "bubble-top",
            Self::Bottom => "bubble-bottom",
        }
    }
}

/// Named message text with application-owned reactions.
#[derive(Clone, Debug)]
pub struct Bubble {
    name: Cow<'static, str>,
    content: Html,
    class: Option<HtmlText>,
    alignment: Option<BubbleAlignment>,
    reactions: Vec<Html>,
}

impl Bubble {
    /// Define the bubble name and message text.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, content: impl Into<HtmlText>) -> Self {
        let name = name.into();
        let mut body = text(content.into());
        body.attributes
            .push(("id".into(), format!("{name}-text").into()));
        Self::rich(name, body)
    }

    /// Use the supplied content as the first child of the message.
    #[must_use]
    pub fn rich(name: impl Into<Cow<'static, str>>, content: Html) -> Self {
        Self {
            name: name.into(),
            content,
            class: None,
            alignment: None,
            reactions: Vec::new(),
        }
    }

    /// Compose a collapsible disclosure body inside a named bubble.
    #[must_use]
    pub fn disclosure(
        name: impl Into<Cow<'static, str>>,
        panel: impl Into<Cow<'static, str>>,
        summary: Html,
        trigger: Button,
        trigger_face: Html,
        details: Vec<Html>,
        expanded: bool,
    ) -> Self {
        let body = Collapsible::new("", panel, trigger)
            .with_container_class("")
            .with_spacing("8")
            .with_trigger_placement(CollapsibleTriggerPlacement::Bottom)
            .render_custom(
                expanded,
                true,
                trigger_face,
                |item| item,
                Some(summary),
                details,
            );
        Self::rich(name, body)
    }

    /// Apply the supplied style classes to the message surface.
    #[must_use]
    pub fn class(mut self, classes: impl Into<HtmlText>) -> Self {
        self.class = Some(classes.into());
        self
    }

    /// Set the horizontal bubble alignment inside a message column.
    #[must_use]
    pub const fn with_alignment(mut self, alignment: BubbleAlignment) -> Self {
        self.alignment = Some(alignment);
        self
    }

    /// Add a named reaction with its current selected state.
    #[must_use]
    pub fn with_reaction(mut self, reaction: Html) -> Self {
        self.reactions.push(reaction);
        self
    }

    /// Add multiple reactions in message reading order.
    #[must_use]
    pub fn with_reactions(mut self, reactions: impl IntoIterator<Item = Html>) -> Self {
        self.reactions.extend(reactions);
        self
    }

    /// Group consecutive bubbles vertically with the supplied spacing.
    #[must_use]
    pub fn group(spacing: impl Into<HtmlText>, bubbles: impl IntoIterator<Item = Html>) -> Html {
        let mut stack = Html::view_element(
            "Stack",
            vec![
                ("class".into(), "example-block".into()),
                ("spacing".into(), spacing.into()),
            ],
            false,
        );
        stack.children.extend(bubbles);
        stack
    }

    /// Render a horizontal reaction bar for bubble actions and counts.
    #[must_use]
    pub fn reaction_bar(
        name: impl Into<Cow<'static, str>>,
        spacing: impl Into<HtmlText>,
        reactions: impl IntoIterator<Item = Html>,
    ) -> Html {
        let mut bar = named("Stack", name.into(), None);
        bar.attributes.extend([
            ("class".into(), "bubble-reactions".into()),
            ("axis".into(), "horizontal".into()),
            ("align".into(), "center".into()),
            ("spacing".into(), spacing.into()),
        ]);
        bar.children.extend(reactions);
        bar
    }

    /// Wrap reaction content in an edge-anchored pill container.
    #[must_use]
    pub fn reaction_pill(edge: BubbleReactionEdge, content: Html) -> Html {
        let mut pill = Html::view_element(
            "Stack",
            vec![(
                "class".into(),
                format!("bubble-pill {}", edge.class()).into(),
            )],
            false,
        );
        pill.children.push(content);
        pill
    }

    /// Wrap a reaction control in an edge-anchored pill with a desktop hover tooltip.
    #[must_use]
    pub fn reaction_tooltip(
        pill_id: impl Into<Cow<'static, str>>,
        tooltip_id: impl Into<Cow<'static, str>>,
        hint: impl Into<HtmlText>,
        edge: BubbleReactionEdge,
        control: Html,
    ) -> Html {
        let mut pill = Html::view_element(
            "Stack",
            vec![
                ("id".into(), pill_id.into().into()),
                ("class".into(), "bubble-pill".into()),
            ],
            false,
        );
        pill.children.push(control);
        let mut tipped = Tooltip::new(tooltip_id, hint)
            .with_desktop_trigger()
            .render(Some(pill));
        tipped
            .attributes
            .push(("class".into(), edge.class().into()));
        tipped
    }

    /// Render the message and the supplied reactions in reading order.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut group = named("Stack", self.name.clone(), None);
        let outgoing = matches!(self.alignment, Some(BubbleAlignment::Outgoing));
        match (&self.class, outgoing) {
            (Some(classes), true) if !classes.is_empty() => {
                group.attributes.push((
                    "class".into(),
                    format!("{} bubble-out", classes.as_ref()).into(),
                ));
            }
            (Some(classes), _) => {
                group.attributes.push(("class".into(), classes.clone()));
            }
            (None, true) => {
                group.attributes.push(("class".into(), "bubble-out".into()));
            }
            (None, false) => {}
        }
        group.children.push(self.content.clone());
        group.children.extend(self.reactions.iter().cloned());
        group
    }
}

/// Copies the current bound button value after a successful desktop action.
pub const CLIPBOARD_VALUE_CLASS: &str = "clipboard-copy-value";

/// A named copy command that carries the displayed application value.
#[derive(Clone, Debug)]
pub struct Clipboard(Button);

impl Clipboard {
    /// Create a copy command and set its registered application action.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self(Button::new(name, label, action))
    }

    /// Render a copy command for the current content.
    #[must_use]
    pub fn render(&self, value: impl Into<HtmlText>) -> Html {
        let mut button = self
            .0
            .clone()
            .append_class(CLIPBOARD_VALUE_CLASS)
            .render(true);
        button.attributes.push(("value".into(), value.into()));
        button
    }

    /// Use a custom button face while keeping the accessible label and exact copy value.
    #[must_use]
    pub fn render_with_content(
        &self,
        value: impl Into<HtmlText>,
        content: Html,
        classes: &str,
    ) -> Html {
        self.0
            .clone()
            .with_utility_classes(String::from(classes))
            .append_class(CLIPBOARD_VALUE_CLASS)
            .with_value(value)
            .render_with_content(content, true)
    }

    /// Send the action's text to the caller's clipboard writer.
    pub fn copy<T>(&self, value: &str, write: impl FnOnce(&str) -> T) -> T {
        write(value)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Change {
    Context,
    Removed,
    Added,
}

/// One text line and its relationship to the compared versions.
#[derive(Clone, Debug)]
pub struct DiffLine {
    content: HtmlText,
    change: Change,
}

impl DiffLine {
    /// Create an unchanged line.
    #[must_use]
    pub fn context(content: impl Into<HtmlText>) -> Self {
        Self {
            content: content.into(),
            change: Change::Context,
        }
    }

    /// Create a line removed from the new content.
    #[must_use]
    pub fn removed(content: impl Into<HtmlText>) -> Self {
        Self {
            content: content.into(),
            change: Change::Removed,
        }
    }

    /// Create a line added to the new content.
    #[must_use]
    pub fn added(content: impl Into<HtmlText>) -> Self {
        Self {
            content: content.into(),
            change: Change::Added,
        }
    }
}

/// Marks a named document whose text can be selected and copied.
pub const SELECTABLE_DOCUMENT_CLASS: &str = "selectable-document";

/// Marks the selected change in a rendered diff.
pub const DIFF_CURRENT_CLASS: &str = "diff-current";

/// A named ordered diff with navigation between changes.
#[derive(Clone, Debug)]
pub struct Diff {
    name: Cow<'static, str>,
    lines: Vec<DiffLine>,
    current: Option<usize>,
}

impl Diff {
    /// Create a diff from an ordered set of document changes.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        lines: impl IntoIterator<Item = DiffLine>,
    ) -> Self {
        Self {
            name: name.into(),
            lines: lines.into_iter().collect(),
            current: None,
        }
    }

    /// Return the zero-based index of the current change.
    #[must_use]
    pub const fn current_change(&self) -> Option<usize> {
        self.current
    }

    /// Visit the next change without passing the end of the document.
    pub fn next_change(&mut self) -> Option<usize> {
        let start = self.current.map_or(0, |index| index + 1);
        let found = self
            .lines
            .iter()
            .enumerate()
            .skip(start)
            .find(|(_, line)| line.change != Change::Context);
        self.visit(found.map(|(index, _)| index))
    }

    /// Visit the previous change without passing the start of the document.
    pub fn previous_change(&mut self) -> Option<usize> {
        let end = self.current.unwrap_or(self.lines.len());
        let found = self.lines[..end]
            .iter()
            .enumerate()
            .rfind(|(_, line)| line.change != Change::Context);
        self.visit(found.map(|(index, _)| index))
    }

    fn visit(&mut self, index: Option<usize>) -> Option<usize> {
        if let Some(index) = index {
            self.current = Some(index);
        }
        index
    }

    /// Render named change controls around the ordered diff.
    #[must_use]
    pub fn render_navigation(
        &self,
        previous: impl Into<HtmlText>,
        next: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Html {
        let action = action.into();
        let first = self.current.unwrap_or(self.lines.len());
        let next_start = self.current.map_or(0, |index| index + 1);
        let previous_available = self.lines[..first]
            .iter()
            .any(|line| line.change != Change::Context);
        let next_available = self.lines[next_start..]
            .iter()
            .any(|line| line.change != Change::Context);
        let mut view = named("Stack", format!("{}-navigation", self.name), None);
        view.children.extend([
            self.render_lines(true),
            Button::new(format!("{}-previous", self.name), previous, action.clone())
                .with_value("previous")
                .render(previous_available),
            Button::new(format!("{}-next", self.name), next, action)
                .with_value("next")
                .render(next_available),
        ]);
        view
    }

    /// Render the ordered lines with their change type.
    #[must_use]
    pub fn render(&self) -> Html {
        self.render_lines(false)
    }

    fn render_lines(&self, interactive: bool) -> Html {
        let mut diff = named("Stack", self.name.clone(), None);
        if interactive {
            diff.attributes
                .push(("class".into(), SELECTABLE_DOCUMENT_CLASS.into()));
        }
        for (index, line) in self.lines.iter().enumerate() {
            let mut node = text(line.content.clone());
            let kind = match line.change {
                Change::Context => "diff-line diff-context",
                Change::Removed => "diff-line diff-removed",
                Change::Added => "diff-line diff-added",
            };
            let classes = if interactive && self.current == Some(index) {
                format!("{kind} {DIFF_CURRENT_CLASS}")
            } else {
                String::from(kind)
            };
            if interactive {
                node.attributes
                    .push(("id".into(), format!("{}-line-{index}", self.name).into()));
            }
            node.attributes.push(("class".into(), classes.into()));
            diff.children.push(node);
        }
        diff
    }
}

/// Two read-only lines from the same position in two document revisions.
#[derive(Clone, Debug)]
pub struct EditorDiff {
    name: Cow<'static, str>,
    before: Vec<HtmlText>,
    after: Vec<HtmlText>,
    line: usize,
}

impl EditorDiff {
    /// Define the two revisions. A removed or added line can have a blank peer.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        before: impl IntoIterator<Item = impl Into<HtmlText>>,
        after: impl IntoIterator<Item = impl Into<HtmlText>>,
    ) -> Self {
        Self {
            name: name.into(),
            before: before.into_iter().map(Into::into).collect(),
            after: after.into_iter().map(Into::into).collect(),
            line: 0,
        }
    }

    /// Reveal the corresponding lines when either revision has a line at the index.
    pub fn reveal(&mut self, index: usize) -> bool {
        if index >= self.before.len().max(self.after.len()) || index == self.line {
            return false;
        }
        self.line = index;
        true
    }

    /// Move to the next pair of lines.
    pub const NEXT: &'static str = "next";

    /// Move to the previous pair of lines.
    pub const PREVIOUS: &'static str = "previous";

    /// Apply one named revision navigation request.
    pub fn navigate(&mut self, direction: &str) -> bool {
        let target = match direction {
            Self::NEXT => self.line.checked_add(1),
            Self::PREVIOUS => self.line.checked_sub(1),
            _ => None,
        };
        target.is_some_and(|line| self.reveal(line))
    }

    /// Render aligned revisions and named controls for their shared line position.
    #[must_use]
    pub fn render_navigation(
        &self,
        previous: impl Into<HtmlText>,
        next: impl Into<HtmlText>,
        action: impl Into<Cow<'static, str>>,
    ) -> Html {
        let action = action.into();
        let mut group = named("Stack", format!("{}-navigation", self.name), None);
        group.children.extend([
            self.render(),
            Button::new(format!("{}-previous", self.name), previous, action.clone())
                .with_value(Self::PREVIOUS)
                .render(self.line > 0),
            Button::new(format!("{}-next", self.name), next, action)
                .with_value(Self::NEXT)
                .render(self.line + 1 < self.before.len().max(self.after.len())),
        ]);
        group
    }

    /// Render aligned read-only lines in one named viewport.
    ///
    /// Keep the line names stable when the caller changes the line-number gutter.
    #[must_use]
    pub fn render_scroll(&self, show_line_numbers: bool) -> Html {
        self.render_scroll_rows(show_line_numbers, false)
    }

    /// Render named column headings above one viewport for both revisions.
    #[must_use]
    pub fn render_labeled_scroll(
        &self,
        show_line_numbers: bool,
        original: impl Into<HtmlText>,
        modified: impl Into<HtmlText>,
    ) -> Html {
        let mut heading = named("Stack", format!("{}-heading", self.name), None);
        heading.attributes.extend([
            ("axis".into(), "horizontal".into()),
            ("class".into(), "editor-diff-row editor-diff-heading".into()),
        ]);
        heading.children.extend([
            Self::revision_cell(format!("{}-heading-gutter", self.name), "".into()),
            Self::revision_cell(format!("{}-original-heading", self.name), original.into()),
            Self::revision_cell(format!("{}-modified-heading", self.name), modified.into()),
        ]);
        Self::style_columns(&mut heading);
        let mut comparison = named("Stack", format!("{}-comparison", self.name), None);
        comparison
            .attributes
            .push(("class".into(), "editor-diff-comparison".into()));
        comparison
            .children
            .extend([heading, self.render_scroll_rows(show_line_numbers, true)]);
        comparison
    }

    fn render_scroll_rows(&self, show_line_numbers: bool, labeled: bool) -> Html {
        let rows = (0..self.before.len().max(self.after.len())).map(|index| {
            let mut row = named("Stack", format!("{}-row-{index}", self.name), None);
            row.attributes.push(("axis".into(), "horizontal".into()));
            if labeled {
                let number = if show_line_numbers {
                    (index + 1).to_string().into()
                } else {
                    "".into()
                };
                row.children.push(Self::revision_cell(
                    format!("{}-line-number-{index}", self.name),
                    number,
                ));
            } else if show_line_numbers {
                row.children.push(text((index + 1).to_string().into()));
            }
            for (suffix, lines) in [("before", &self.before), ("after", &self.after)] {
                row.children.push(Self::revision_cell(
                    format!("{}-{suffix}-{index}", self.name),
                    lines.get(index).cloned().unwrap_or_else(|| "".into()),
                ));
            }
            if labeled {
                row.attributes
                    .push(("class".into(), "editor-diff-row".into()));
                Self::style_columns(&mut row);
            }
            row
        });
        let mut viewport = scroll_rows(self.name.clone(), rows);
        if let Some((_, classes)) = viewport
            .attributes
            .iter_mut()
            .find(|(name, _)| name.name() == Some("class"))
        {
            let layout = if labeled { " editor-diff-viewport" } else { "" };
            *classes = format!("{} {SELECTABLE_DOCUMENT_CLASS}{layout}", classes.as_ref()).into();
        }
        viewport
    }

    fn revision_cell(name: String, label: HtmlText) -> Html {
        let mut cell = text(label);
        cell.attributes.push(("id".into(), name.into()));
        cell
    }

    fn style_columns(row: &mut Html) {
        let content = core::mem::take(&mut row.children);
        row.children.extend(
            content
                .into_iter()
                .zip([
                    "editor-diff-gutter",
                    "editor-diff-cell editor-diff-original",
                    "editor-diff-cell editor-diff-modified",
                ])
                .map(|(child, class)| {
                    let mut column = Html::view_element(
                        "Stack",
                        alloc::vec![("class".into(), class.into())],
                        false,
                    );
                    column.children.push(child);
                    column
                }),
        );
    }

    /// Render the two read-only lines at the shared document position.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut group = named("Stack", self.name.clone(), None);
        group.attributes.push(("axis".into(), "horizontal".into()));
        let pane = |suffix, lines: &[HtmlText]| {
            let mut line = text(lines.get(self.line).cloned().unwrap_or_else(|| "".into()));
            line.attributes.extend([
                ("id".into(), format!("{}-{suffix}", self.name).into()),
                ("enabled".into(), "false".into()),
            ]);
            line
        };
        group
            .children
            .extend([pane("before", &self.before), pane("after", &self.after)]);
        group
    }
}

/// Marks a named textarea that keeps document selection and history.
pub const EDITOR_CLASS: &str = "document-editor";

/// A named editable document and its current text.
#[derive(Clone, Debug)]
pub struct Editor {
    name: Cow<'static, str>,
    label: HtmlText,
    content: String,
    submit: Cow<'static, str>,
    read_only: bool,
}

impl Editor {
    /// Define the field's name, accessible label, initial content, and submit action.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        content: impl Into<String>,
        submit: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            content: content.into(),
            submit: submit.into(),
            read_only: false,
        }
    }

    /// Apply a text edit if the range is valid UTF-8 and edits are allowed.
    pub fn replace(&mut self, range: Range<usize>, text: &str) -> bool {
        if self.read_only
            || self
                .content
                .get(range.clone())
                .is_none_or(|current| current == text)
        {
            return false;
        }
        self.content.replace_range(range, text);
        true
    }

    /// Allow or prevent further edits and submissions.
    pub const fn set_read_only(&mut self, read_only: bool) {
        self.read_only = read_only;
    }

    /// Render the current document value with its available actions.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut editor = Textarea::new(self.name.clone(), self.label.clone())
            .with_submit(self.submit.clone())
            .render(self.content.clone(), !self.read_only);
        editor
            .attributes
            .push(("class".into(), EDITOR_CLASS.into()));
        editor
    }

    /// Send each edit to the document. Enter adds a line break.
    #[must_use]
    pub fn render_live(&self, change: impl Into<Cow<'static, str>>, classes: &str) -> Html {
        let mut editor = TextInput::new(self.name.clone(), self.label.clone())
            .with_change(change)
            .render_as("Textarea", self.content.clone(), true);
        let lock = if self.read_only {
            crate::shared::input_format::READ_ONLY
        } else {
            ""
        };
        editor.attributes.push((
            "class".into(),
            format!("{EDITOR_CLASS} {classes} {lock}").into(),
        ));
        editor
    }
}

/// A named message with separate content and action parts.
#[derive(Clone, Debug)]
pub struct Message {
    name: Cow<'static, str>,
    sender: HtmlText,
    bubbles: Vec<Html>,
    actions: Vec<Html>,
}

impl Message {
    /// Define the message key and sender.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, sender: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            sender: sender.into(),
            bubbles: Vec::new(),
            actions: Vec::new(),
        }
    }

    /// Add a bubble in message reading order.
    #[must_use]
    pub fn with_bubble(mut self, bubble: Html) -> Self {
        self.bubbles.push(bubble);
        self
    }

    /// Add a named action to this message.
    #[must_use]
    pub fn with_action(mut self, action: Html) -> Self {
        self.actions.push(action);
        self
    }

    /// Render the sender, message parts, and commands in reading order.
    #[must_use]
    pub fn render(&self) -> Html {
        let mut group = named("Stack", self.name.clone(), Some(self.sender.clone()));
        group.children.push(text(self.sender.clone()));
        group.children.extend(self.bubbles.iter().cloned());
        group.children.extend(self.actions.iter().cloned());
        group
    }
}

/// A named conversation that keeps reading and streaming state by message key.
#[derive(Clone, Debug)]
pub struct MessageScroller {
    name: Cow<'static, str>,
    messages: Vec<(String, String)>,
    reading: Option<String>,
}

impl MessageScroller {
    /// Create the conversation in chronological order.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        messages: impl IntoIterator<Item = (impl Into<String>, String)>,
    ) -> Self {
        let mut result = Self {
            name: name.into(),
            messages: Vec::new(),
            reading: None,
        };
        for (key, message) in messages {
            let key = key.into();
            if !result.contains(&key) {
                result.messages.push((key, message));
            }
        }
        result
    }

    /// Record the stable key of the message in the current reading position.
    pub fn reading(&mut self, key: &str) -> bool {
        if self.reading.as_deref() == Some(key) || !self.contains(key) {
            return false;
        }
        self.reading = Some(String::from(key));
        true
    }

    /// Return the message key in the current reading position.
    #[must_use]
    pub fn reading_key(&self) -> Option<&str> {
        self.reading.as_deref()
    }

    /// Add one older message. An existing message keeps its identity and content.
    pub fn prepend(&mut self, key: impl Into<String>, content: impl Into<String>) -> bool {
        let key = key.into();
        if self.contains(&key) {
            return false;
        }
        self.messages.insert(0, (key, content.into()));
        true
    }

    /// Extend a streaming response in its current row.
    pub fn append_chunk(&mut self, key: &str, chunk: &str) -> bool {
        let Some((_, message)) = self
            .messages
            .iter_mut()
            .find(|(existing, _)| existing == key)
        else {
            return false;
        };
        if chunk.is_empty() {
            return false;
        }
        message.push_str(chunk);
        true
    }

    /// Render one ordered row per message key inside a desktop scroll region.
    #[must_use]
    pub fn render(&self) -> Html {
        scroll_rows(
            self.name.clone(),
            self.messages.iter().map(|(key, content)| {
                let mut node = text(content.clone().into());
                node.attributes.push(("id".into(), key.clone().into()));
                node
            }),
        )
    }

    fn contains(&self, key: &str) -> bool {
        self.messages.iter().any(|(existing, _)| existing == key)
    }
}
