//! Visual status controls shared by application hosts.

use alloc::{
    borrow::{Cow, ToOwned},
    boxed::Box,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::num::{NonZeroU32, NonZeroUsize};

pub use foundation_ui_traits::drawing::{DrawingCommand, DrawingMark};
use foundation_ui_traits::{
    drawing::{Drawing, DrawingFit},
    Html, HtmlText,
};

use super::charts::{coordinate, drawing_index, variants, BarFill, BarOrigin, RadarStyle};
use super::Picture;
use crate::shared::{avatar::avatar_initials, plot::LinearScale};

/// Text, a dot, or a named icon for a badge.
#[derive(Clone, Debug)]
pub enum BadgeContent {
    /// Display a number up to the supplied maximum.
    Count {
        /// The current count.
        value: usize,
        /// The largest exact count to display.
        maximum: usize,
    },
    /// Display a status dot.
    Dot,
    /// Display a caller-supplied icon.
    Icon(Html),
}

/// The size of a badge. Both compact sizes use the same icon diameter.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BadgeSize {
    XSmall,
    Small,
    #[default]
    Medium,
    Large,
}

/// The background color of the indicator.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BadgeColor {
    Red,
    Green,
    Blue,
    Cyan,
    Yellow,
}

/// A status indicator that preserves its attached control.
#[derive(Clone, Debug)]
pub struct Badge {
    name: Cow<'static, str>,
    label: HtmlText,
    size: Option<BadgeSize>,
    color: Option<BadgeColor>,
    overlay_icon: bool,
}

impl Badge {
    /// Set the indicator name and its accessible status.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            size: None,
            color: None,
            overlay_icon: false,
        }
    }

    /// Set the indicator size. A dot keeps its fixed diameter.
    #[must_use]
    pub fn with_size(mut self, size: BadgeSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Set the indicator background without changing the attached control.
    #[must_use]
    pub fn with_color(mut self, color: BadgeColor) -> Self {
        self.color = Some(color);
        self
    }

    /// Place the icon over the bottom corner of a picture. By default, icons sit beside the content.
    #[must_use]
    pub fn with_icon_overlay(mut self) -> Self {
        self.overlay_icon = true;
        self
    }

    /// Render the attached control and an indicator when its content requests one.
    #[must_use]
    pub fn render(&self, child: Html, content: BadgeContent) -> Html {
        let indicator = match content {
            BadgeContent::Count { value: 0, .. } => return child,
            BadgeContent::Count { value, maximum } => {
                let count = if value > maximum {
                    format!("{maximum}+")
                } else {
                    value.to_string()
                };
                let mut indicator = self.indicator("Text", "badge-count");
                set_text(&mut indicator, count.into());
                indicator
            }
            BadgeContent::Dot => {
                let mut indicator = self.indicator("Text", "badge-dot");
                set_text(&mut indicator, "●".into());
                indicator
            }
            BadgeContent::Icon(icon) => {
                let mut indicator = self.indicator("Stack", "badge-icon");
                indicator.children.push(icon);
                indicator
            }
        };
        let mut badge = Html::view_element("Stack", vec![("class".into(), "badge".into())], false);
        badge.children.extend([child, indicator]);
        badge
    }

    fn indicator(&self, tag: &'static str, class: &'static str) -> Html {
        let mut classes = class.to_string();
        if self.overlay_icon && class == "badge-icon" {
            classes.push_str(" badge-overlay");
        }
        if let Some(size) = self.size {
            classes.push_str(match size {
                BadgeSize::XSmall => " badge-xsmall",
                BadgeSize::Small => " badge-small",
                BadgeSize::Medium => " badge-medium",
                BadgeSize::Large => " badge-large",
            });
        }
        if let Some(color) = self.color {
            classes.push_str(match color {
                BadgeColor::Red => " badge-red",
                BadgeColor::Green => " badge-green",
                BadgeColor::Blue => " badge-blue",
                BadgeColor::Cyan => " badge-cyan",
                BadgeColor::Yellow => " badge-yellow",
            });
        }
        Html::view_element(
            tag,
            vec![
                ("id".into(), self.name.clone().into()),
                ("a11y_label".into(), self.label.clone()),
                ("class".into(), classes.into()),
            ],
            false,
        )
    }
}

/// The status palette used for a tag.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TagVariant {
    /// The primary palette.
    #[default]
    Primary,
    /// The secondary palette.
    Secondary,
    /// A completed or successful state.
    Success,
    /// A condition that needs attention.
    Warning,
    /// A dangerous or failed state.
    Danger,
    /// An informational state.
    Info,
}

impl TagVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Primary => "tag-primary",
            Self::Secondary => "tag-secondary",
            Self::Success => "tag-success",
            Self::Warning => "tag-warning",
            Self::Danger => "tag-danger",
            Self::Info => "tag-info",
        }
    }
}

/// Whether a tag uses a solid field or a border.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TagStyle {
    /// Fill the tag interior.
    #[default]
    Filled,
    /// Outline the tag border.
    Outline,
}

/// The outline of a tag.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TagShape {
    /// Use rounded corners.
    #[default]
    Rounded,
    /// Use square corners.
    Square,
}

/// The size of a tag. Medium keeps the default host size.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TagSize {
    /// The smallest tag size.
    XSmall,
    /// One step below medium.
    Small,
    /// The default tag size.
    #[default]
    Medium,
    /// One step above medium.
    Large,
}

impl TagSize {
    const fn class(self) -> &'static str {
        match self {
            Self::XSmall => "tag-xsmall",
            Self::Small => "tag-small",
            Self::Medium => "tag-medium",
            Self::Large => "tag-large",
        }
    }
}

/// A named label with a semantic status palette.
#[derive(Clone, Debug)]
pub struct Tag {
    name: Cow<'static, str>,
    label: HtmlText,
    variant: TagVariant,
    style: TagStyle,
    shape: TagShape,
    size: Option<TagSize>,
    utility_classes: Option<Cow<'static, str>>,
}

impl Tag {
    /// Set the name, visible label, and status palette.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        variant: TagVariant,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            variant,
            style: TagStyle::default(),
            shape: TagShape::default(),
            size: None,
            utility_classes: None,
        }
    }

    /// Set the fill and corner choices.
    #[must_use]
    pub fn with_appearance(mut self, style: TagStyle, shape: TagShape) -> Self {
        self.style = style;
        self.shape = shape;
        self
    }

    /// Set the tag size without changing the label or status palette.
    #[must_use]
    pub const fn with_size(mut self, size: TagSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Add caller-owned utility classes after the tag classes.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Render the label and its semantic style classes.
    #[must_use]
    pub fn render(&self) -> Html {
        let style = match self.style {
            TagStyle::Filled => "tag-filled",
            TagStyle::Outline => "tag-outline",
        };
        let shape = match self.shape {
            TagShape::Rounded => "tag-rounded",
            TagShape::Square => "tag-square",
        };
        let mut classes = format!("tag {} {style} {shape}", self.variant.class());
        if let Some(size) = self.size {
            classes.push(' ');
            classes.push_str(size.class());
        }
        if let Some(extra) = &self.utility_classes {
            classes.push(' ');
            classes.push_str(extra);
        }
        let mut label = Html::view_element(
            "Text",
            vec![
                ("id".into(), self.name.clone().into()),
                ("class".into(), classes.into()),
            ],
            false,
        );
        set_text(&mut label, self.label.clone());
        label
    }
}

/// The portrait size of an avatar or avatar group.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AvatarSize {
    /// The extra-small portrait size.
    XSmall,
    /// The small portrait size.
    Small,
    /// The default medium portrait size.
    #[default]
    Medium,
    /// The large portrait size.
    Large,
}

impl AvatarSize {
    /// Return the utility class for this portrait size.
    #[must_use]
    pub const fn class(self) -> &'static str {
        match self {
            Self::XSmall => "avatar-xs",
            Self::Small => "avatar-sm",
            Self::Medium => "avatar-md",
            Self::Large => "avatar-lg",
        }
    }

    /// Return the overlap spacing class for this portrait size.
    #[must_use]
    pub const fn overlap_class(self) -> &'static str {
        match self {
            Self::XSmall => "avatar-overlap-xs",
            Self::Small => "avatar-overlap-sm",
            Self::Medium => "avatar-overlap-md",
            Self::Large => "avatar-overlap-lg",
        }
    }

    /// Return the square pixel diameter for this portrait size.
    #[must_use]
    pub const fn diameter(self) -> u16 {
        match self {
            Self::XSmall => 16,
            Self::Small => 24,
            Self::Medium => 48,
            Self::Large => 80,
        }
    }
}

/// A named portrait with a readable fallback.
#[derive(Clone, Debug)]
pub struct Avatar {
    name: Cow<'static, str>,
    person: HtmlText,
    size: Option<AvatarSize>,
    utility_classes: Option<Cow<'static, str>>,
    fallback_icon: Option<Vec<DrawingMark>>,
    initials: Option<HtmlText>,
}

impl Avatar {
    /// Set the avatar name and the person's displayed name.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, person: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            person: person.into(),
            size: None,
            utility_classes: None,
            fallback_icon: None,
            initials: None,
        }
    }

    /// Override the fallback initials while keeping the person's accessible name.
    #[must_use]
    pub fn with_initials(mut self, initials: impl Into<HtmlText>) -> Self {
        self.initials = Some(initials.into());
        self
    }

    /// Set the portrait size. Omit this to keep the default size.
    #[must_use]
    pub const fn with_size(mut self, size: AvatarSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Append caller-owned utility classes after the avatar classes.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Set inline vector marks shown when no image source is available.
    #[must_use]
    pub fn with_fallback_icon(mut self, marks: Vec<DrawingMark>) -> Self {
        self.fallback_icon = Some(marks);
        self
    }

    fn append_utility_class(mut self, class: &str) -> Self {
        self.utility_classes = Some(match self.utility_classes {
            Some(existing) if !existing.is_empty() => format!("{existing} {class}").into(),
            _ => class.to_owned().into(),
        });
        self
    }

    fn build_classes(&self, base: &str) -> String {
        let mut classes = base.to_string();
        if let Some(size) = self.size {
            classes.push(' ');
            classes.push_str(size.class());
        }
        if let Some(extra) = self
            .utility_classes
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            classes.push(' ');
            classes.push_str(extra);
        }
        classes
    }

    /// Render a resolved image, a fallback icon, or the person's initials.
    #[must_use]
    pub fn render(&self, source: Option<HtmlText>) -> Html {
        if let Some(source) = source {
            return Picture::new(self.name.clone(), self.person.clone())
                .with_utility_classes(self.build_classes("avatar"))
                .render(source);
        }
        if let Some(marks) = &self.fallback_icon {
            let side = self.size.map_or(52, AvatarSize::diameter);
            if let Some(icon) = Icon::new(self.name.clone(), self.person.clone())
                .with_size(side)
                .with_utility_classes(self.build_classes("avatar-placeholder"))
                .render_inline(marks.clone())
            {
                return icon;
            }
        }
        let mut view = Html::view_element(
            "Text",
            vec![
                ("id".into(), self.name.clone().into()),
                ("a11y_label".into(), self.person.clone()),
                ("class".into(), self.build_classes("avatar avatar-fallback").into()),
            ],
            false,
        );
        let fallback = self
            .initials
            .clone()
            .unwrap_or_else(|| avatar_initials(&self.person).into());
        set_text(&mut view, fallback);
        view
    }
}

/// Scroll container options applied when an avatar group reaches a threshold size.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AvatarGroupOverflowScroll {
    /// Stable element identifier for the outer `<Scroll>` container.
    pub scroll_id: Cow<'static, str>,
    /// Utility classes applied to the outer `<Scroll>` container.
    pub scroll_classes: Cow<'static, str>,
    /// Optional utility class appended to the inner avatar row when scrolling activates.
    pub row_class: Option<Cow<'static, str>>,
    /// Minimum avatar portrait size that activates the scroll wrapper.
    pub min_size: AvatarSize,
}

/// A named group with a visible limit and optional overflow count.
#[derive(Clone, Debug)]
pub struct AvatarGroup {
    name: Cow<'static, str>,
    limit: NonZeroUsize,
    overflow: Option<Cow<'static, str>>,
    ellipsis: Option<Cow<'static, str>>,
    size: Option<AvatarSize>,
    overlap: bool,
    reversed: bool,
    fallback_icon: Option<Vec<DrawingMark>>,
    utility_classes: Option<Cow<'static, str>>,
    overflow_scroll: Option<AvatarGroupOverflowScroll>,
}

impl AvatarGroup {
    /// Set the group name and the maximum visible count.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, limit: NonZeroUsize) -> Self {
        Self {
            name: name.into(),
            limit,
            overflow: None,
            ellipsis: None,
            size: None,
            overlap: false,
            reversed: false,
            fallback_icon: None,
            utility_classes: None,
            overflow_scroll: None,
        }
    }

    /// Give the overflow count a stable name.
    #[must_use]
    pub fn with_overflow(mut self, name: impl Into<Cow<'static, str>>) -> Self {
        self.overflow = Some(name.into());
        self
    }

    /// Show a named ellipsis avatar when members exceed the visible limit.
    #[must_use]
    pub fn with_ellipsis(mut self, name: impl Into<Cow<'static, str>>) -> Self {
        self.ellipsis = Some(name.into());
        self
    }

    /// Set the portrait size applied to each member in the group.
    #[must_use]
    pub const fn with_size(mut self, size: AvatarSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Apply size-matched overlap spacing after the first visible member.
    #[must_use]
    pub const fn with_overlap(mut self) -> Self {
        self.overlap = true;
        self
    }

    /// Reverse rendered child order so earlier members paint over later ones.
    #[must_use]
    pub const fn with_reversed(mut self) -> Self {
        self.reversed = true;
        self
    }

    /// Set fallback icon marks for group members that lack an image source.
    #[must_use]
    pub fn with_fallback_icon(mut self, marks: Vec<DrawingMark>) -> Self {
        self.fallback_icon = Some(marks);
        self
    }

    /// Append caller-owned utility classes to the group container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = Some(classes.into());
        self
    }

    /// Wrap the group in a `<Scroll>` container when its portrait size meets `scroll.min_size`.
    #[must_use]
    pub fn with_overflow_scroll(mut self, scroll: AvatarGroupOverflowScroll) -> Self {
        self.overflow_scroll = Some(scroll);
        self
    }

    /// Conditionally enable overflow scrolling for surfaces that need a scroll wrapper.
    #[must_use]
    pub fn with_overflow_scroll_when(
        self,
        enabled: bool,
        scroll: AvatarGroupOverflowScroll,
    ) -> Self {
        if enabled {
            self.with_overflow_scroll(scroll)
        } else {
            self
        }
    }

    /// Render the given portraits in order and report any additional items.
    #[must_use]
    pub fn render(&self, members: &[(Avatar, Option<HtmlText>)]) -> Html {
        let active_scroll = self.overflow_scroll.as_ref().filter(|scroll| {
            self.size.unwrap_or_default().diameter() >= scroll.min_size.diameter()
        });
        let mut classes = match self
            .utility_classes
            .as_deref()
            .filter(|extra| !extra.is_empty())
        {
            Some(extra) => format!("avatar-group {extra}"),
            None => "avatar-group".to_string(),
        };
        if let Some(extra) = active_scroll
            .and_then(|scroll| scroll.row_class.as_deref())
            .filter(|extra| !extra.is_empty())
        {
            classes.push(' ');
            classes.push_str(extra);
        }
        let mut view = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("axis".into(), "horizontal".into()),
                ("class".into(), classes.into()),
            ],
            false,
        );
        view.children.extend(
            members
                .iter()
                .take(self.limit.get())
                .enumerate()
                .map(|(index, (avatar, source))| {
                    let mut member = avatar.clone();
                    if member.size.is_none() {
                        if let Some(size) = self.size {
                            member = member.with_size(size);
                        }
                    }
                    if member.fallback_icon.is_none() {
                        if let Some(marks) = &self.fallback_icon {
                            member = member.with_fallback_icon(marks.clone());
                        }
                    }
                    if self.overlap && index > 0 {
                        let overlap_class = member.size.unwrap_or_default().overlap_class();
                        member = member.append_utility_class(overlap_class);
                    }
                    member.render(source.clone())
                }),
        );
        let remaining = members.len().saturating_sub(self.limit.get());
        if remaining != 0 {
            if let Some(name) = &self.ellipsis {
                let mut dots = Avatar::new(name.clone(), "⋯").with_utility_classes("avatar-dots");
                if let Some(size) = self.size {
                    dots = dots.with_size(size);
                }
                view.children.push(dots.render(None));
            } else if let Some(name) = &self.overflow {
                let mut overflow =
                    Html::view_element("Text", vec![("id".into(), name.clone().into())], false);
                set_text(&mut overflow, format!("+{remaining}").into());
                view.children.push(overflow);
            }
        }
        if self.reversed {
            view.children.reverse();
        }
        if let Some(scroll) = active_scroll {
            let mut scroll_attrs = vec![("id".into(), scroll.scroll_id.clone().into())];
            if !scroll.scroll_classes.is_empty() {
                scroll_attrs.push(("class".into(), scroll.scroll_classes.clone().into()));
            }
            let mut wrapper = Html::view_element("Scroll", scroll_attrs, false);
            wrapper.children.push(view);
            return wrapper;
        }
        view
    }
}

/// A named glyph loaded from a caller-registered asset or inline vector marks.
#[derive(Clone, Debug)]
pub struct Icon {
    picture: Picture,
    size: Option<u16>,
    rotation_deg: f32,
}

impl Icon {
    /// Set the glyph name and its alternative text.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            picture: Picture::new(name, label).with_utility_classes("icon"),
            size: None,
            rotation_deg: 0.0,
        }
    }

    /// Set size, color, or transform classes defined by the caller's theme.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.picture = self
            .picture
            .with_utility_classes(format!("icon {}", classes.into()));
        self
    }

    /// Set an explicit square pixel size for both asset and inline drawings.
    #[must_use]
    pub const fn with_size(mut self, size: u16) -> Self {
        self.size = Some(size);
        self
    }

    /// Rotate inline vector marks clockwise by `degrees` around the icon center.
    #[must_use]
    pub const fn with_rotation_deg(mut self, degrees: f32) -> Self {
        self.rotation_deg = degrees;
        self
    }

    /// Rotate `marks` clockwise by `degrees` around the center `[0.5, 0.5]`.
    #[must_use]
    pub fn rotate_marks(marks: &[DrawingMark], degrees: f32) -> Vec<DrawingMark> {
        if degrees == 0.0 || !degrees.is_finite() {
            return marks.to_vec();
        }
        let radians = degrees.to_radians();
        let cos = libm::cosf(radians);
        let sin = libm::sinf(radians);
        let rotate_point = |[x, y]: [f32; 2]| -> [f32; 2] {
            let dx = x - 0.5;
            let dy = y - 0.5;
            [0.5 + dx * cos - dy * sin, 0.5 + dx * sin + dy * cos]
        };
        marks
            .iter()
            .map(|mark| DrawingMark {
                name: mark.name.clone(),
                color: mark.color,
                stroke_width: mark.stroke_width,
                commands: mark
                    .commands
                    .iter()
                    .map(|cmd| match *cmd {
                        DrawingCommand::Move(p) => DrawingCommand::Move(rotate_point(p)),
                        DrawingCommand::Line(p) => DrawingCommand::Line(rotate_point(p)),
                        DrawingCommand::Cubic(a, b, p) => DrawingCommand::Cubic(
                            rotate_point(a),
                            rotate_point(b),
                            rotate_point(p),
                        ),
                        DrawingCommand::Close => DrawingCommand::Close,
                    })
                    .collect(),
            })
            .collect()
    }

    /// Return the Lucide `Search` vector geometry in a 24 by 24 coordinate space.
    #[must_use]
    pub fn search_marks(color: u32) -> Vec<DrawingMark> {
        let p = |x: f32, y: f32| [x / 24.0, y / 24.0];
        let k = 8.0 * 0.552_284_8;
        let stroke_width = 2.0 / 24.0;
        vec![
            DrawingMark {
                name: "search-lens".to_owned(),
                color,
                stroke_width,
                commands: vec![
                    DrawingCommand::Move(p(19.0, 11.0)),
                    DrawingCommand::Cubic(p(19.0, 11.0 + k), p(11.0 + k, 19.0), p(11.0, 19.0)),
                    DrawingCommand::Cubic(p(11.0 - k, 19.0), p(3.0, 11.0 + k), p(3.0, 11.0)),
                    DrawingCommand::Cubic(p(3.0, 11.0 - k), p(11.0 - k, 3.0), p(11.0, 3.0)),
                    DrawingCommand::Cubic(p(11.0 + k, 3.0), p(19.0, 11.0 - k), p(19.0, 11.0)),
                    DrawingCommand::Close,
                ],
            },
            DrawingMark {
                name: "search-handle".to_owned(),
                color,
                stroke_width,
                commands: vec![
                    DrawingCommand::Move(p(16.66, 16.66)),
                    DrawingCommand::Line(p(21.0, 21.0)),
                ],
            },
        ]
    }

    /// Return the Lucide `ArrowUp` vector geometry in a 24 by 24 coordinate space.
    #[must_use]
    pub fn arrow_up_marks(color: u32) -> Vec<DrawingMark> {
        let p = |x: f32, y: f32| [x / 24.0, y / 24.0];
        let stroke_width = 2.0 / 24.0;
        vec![
            DrawingMark {
                name: "arrow-head".to_owned(),
                color,
                stroke_width,
                commands: vec![
                    DrawingCommand::Move(p(5.0, 12.0)),
                    DrawingCommand::Line(p(12.0, 5.0)),
                    DrawingCommand::Line(p(19.0, 12.0)),
                ],
            },
            DrawingMark {
                name: "arrow-shaft".to_owned(),
                color,
                stroke_width,
                commands: vec![
                    DrawingCommand::Move(p(12.0, 19.0)),
                    DrawingCommand::Line(p(12.0, 5.0)),
                ],
            },
        ]
    }

    /// Render the glyph from its asset key.
    #[must_use]
    pub fn render(&self, asset: impl Into<HtmlText>) -> Html {
        let mut node = self.picture.render(asset);
        if let Some(size) = self.size {
            let side: HtmlText = size.to_string().into();
            node.attributes
                .extend([("width".into(), side.clone()), ("height".into(), side)]);
        }
        node
    }

    /// Render validated inline vector geometry. An empty label marks a decorative glyph.
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "Keep public Icon::render_inline signature compatible with existing callers"
    )]
    pub fn render_inline(&self, marks: Vec<DrawingMark>) -> Option<Html> {
        let marks = Self::rotate_marks(&marks, self.rotation_deg);
        let drawing = Drawing {
            fit: DrawingFit::Contain,
            marks,
        };
        if drawing.marks.is_empty() || !drawing.is_valid() {
            return None;
        }
        let side: HtmlText = self.size.unwrap_or(24).to_string().into();
        Some(self.picture.render_node(
            "DrawingSurface",
            vec![
                ("width".into(), side.clone()),
                ("height".into(), side),
                ("drawing".into(), drawing.to_attribute().into()),
            ],
        ))
    }
}

mod descriptions;
pub use descriptions::DescriptionItem;

/// An entry in a description list.
#[derive(Clone, Debug)]
pub enum DescriptionEntry {
    /// Present the label and value together across the specified columns.
    Pair {
        /// The stable name of the pair.
        name: Cow<'static, str>,
        /// The visible label.
        label: HtmlText,
        /// The visible value.
        value: HtmlText,
        /// The number of columns occupied by this pair.
        span: NonZeroUsize,
    },
    /// Start a separate row with the supplied separator.
    Separator(Html),
}

/// A list of named label and value pairs.
#[derive(Clone, Debug)]
pub struct DescriptionList {
    name: Cow<'static, str>,
    columns: NonZeroUsize,
    vertical: bool,
    bordered: bool,
    mobile: bool,
}

impl DescriptionList {
    /// Set the list name and available columns per row.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, columns: NonZeroUsize) -> Self {
        Self {
            name: name.into(),
            columns,
            vertical: false,
            bordered: false,
            mobile: false,
        }
    }

    /// Set whether values appear below labels and whether the list has a border.
    #[must_use]
    pub fn with_appearance(mut self, vertical: bool, bordered: bool) -> Self {
        self.vertical = vertical;
        self.bordered = bordered;
        self
    }

    /// Collapse multi-column rows to one column on narrow mobile viewports.
    #[must_use]
    pub const fn with_mobile_layout(mut self, mobile: bool) -> Self {
        self.mobile = mobile;
        self
    }

    /// Arrange pairs in reading order and put each separator between rows.
    #[must_use]
    pub fn render(&self, entries: &[DescriptionEntry]) -> Html {
        let classes = if self.bordered {
            "description-list description-list-bordered"
        } else {
            "description-list"
        };
        let mut view = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("class".into(), classes.into()),
            ],
            false,
        );
        let columns = if self.mobile { 1 } else { self.columns.get() };
        let mut used = 0;
        let mut row = description_row();
        for entry in entries {
            let DescriptionEntry::Pair {
                name,
                label,
                value,
                span,
            } = entry
            else {
                if let DescriptionEntry::Separator(separator) = entry {
                    if used != 0 {
                        view.children
                            .push(core::mem::replace(&mut row, description_row()));
                        used = 0;
                    }
                    view.children.push(separator.clone());
                }
                continue;
            };
            let span = span.get().min(columns);
            if span > columns - used && used != 0 {
                view.children
                    .push(core::mem::replace(&mut row, description_row()));
                used = 0;
            }
            let (axis, spacing) = if self.vertical {
                ("vertical", "4")
            } else {
                ("horizontal", "8")
            };
            let hundredths = span as u128 * 10_000 / columns as u128;
            let width = format!("{}.{:02}%", hundredths / 100, hundredths % 100);
            let mut pair = Html::view_element(
                "Stack",
                vec![
                    ("id".into(), name.clone().into()),
                    ("axis".into(), axis.into()),
                    ("spacing".into(), spacing.into()),
                    ("width".into(), width.into()),
                ],
                false,
            );
            for value in [label, value] {
                let mut text = Html::view_element("Text", vec![], false);
                set_text(&mut text, value.clone());
                pair.children.push(text);
            }
            row.children.push(pair);
            used += span;
        }
        if used != 0 {
            view.children.push(row);
        }
        view
    }
}

fn description_row() -> Html {
    Html::view_element("Stack", vec![("axis".into(), "horizontal".into())], false)
}

/// The logical position of marker content within its row.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MarkerAlignment {
    /// Place content on the start side.
    #[default]
    Start,
    /// Center content in the row.
    Center,
    /// Place content on the end side.
    End,
}

/// The decoration that surrounds marker content.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MarkerVariant {
    /// Show the content by itself.
    #[default]
    Plain,
    /// Fill the free space with a line.
    Separator,
    /// Add a border below the row.
    Border,
}

/// A named row that pairs an optional icon with a readable status.
#[derive(Clone, Debug)]
pub struct Marker {
    name: Cow<'static, str>,
    status_name: Cow<'static, str>,
    alignment: MarkerAlignment,
    variant: MarkerVariant,
    utility_classes: Cow<'static, str>,
    status_classes: Cow<'static, str>,
    separator_classes: Cow<'static, str>,
    trailing: Option<Box<Html>>,
}

impl Marker {
    /// Set the marker name and the name of its status.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        status_name: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            name: name.into(),
            status_name: status_name.into(),
            alignment: MarkerAlignment::Start,
            variant: MarkerVariant::Plain,
            utility_classes: Cow::Borrowed(""),
            status_classes: Cow::Borrowed("marker-status"),
            separator_classes: Cow::Borrowed(""),
            trailing: None,
        }
    }

    /// Set the logical content position and row decoration.
    #[must_use]
    pub const fn with_appearance(
        mut self,
        alignment: MarkerAlignment,
        variant: MarkerVariant,
    ) -> Self {
        self.alignment = alignment;
        self.variant = variant;
        self
    }

    /// Append caller-owned utility classes to the marker row container.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.utility_classes = classes.into();
        self
    }

    /// Append caller-owned utility classes to the status text node.
    #[must_use]
    pub fn with_status_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        let extra = classes.into();
        if !extra.is_empty() {
            self.status_classes = format!("marker-status {extra}").into();
        }
        self
    }

    /// Append caller-owned utility classes to separator lines.
    #[must_use]
    pub fn with_separator_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.separator_classes = classes.into();
        self
    }

    /// Attach a trailing action element such as a Retry or Open draft button.
    #[must_use]
    pub fn with_trailing(mut self, trailing: Html) -> Self {
        self.trailing = Some(Box::new(trailing));
        self
    }

    /// Render the status and the available icon. A custom icon replaces the loading indicator.
    #[must_use]
    pub fn render(
        &self,
        status: impl Into<HtmlText>,
        icon: Option<Html>,
        loading_indicator: Option<Html>,
    ) -> Html {
        let mut text = Html::view_element(
            "Text",
            vec![
                ("id".into(), self.status_name.clone().into()),
                ("class".into(), self.status_classes.clone().into()),
            ],
            false,
        );
        set_text(&mut text, status.into());
        self.render_with_content(text, icon, loading_indicator)
    }

    /// Render a typed content slot such as a Shimmer or a caller-supplied label.
    /// A custom icon replaces the loading indicator.
    #[must_use]
    pub fn render_with_content(
        &self,
        content: Html,
        icon: Option<Html>,
        loading_indicator: Option<Html>,
    ) -> Html {
        let alignment = match self.alignment {
            MarkerAlignment::Start => "marker-start",
            MarkerAlignment::Center => "marker-center",
            MarkerAlignment::End => "marker-end",
        };
        let variant = match self.variant {
            MarkerVariant::Plain => "marker-plain",
            MarkerVariant::Separator => "marker-separator",
            MarkerVariant::Border => "marker-border",
        };
        let classes = if self.utility_classes.is_empty() {
            format!("marker {alignment} {variant}")
        } else {
            format!("marker {alignment} {variant} {}", self.utility_classes)
        };
        let mut view = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("axis".into(), "horizontal".into()),
                ("class".into(), classes.into()),
            ],
            false,
        );
        let line = |side: &str| {
            let line_class = if self.separator_classes.is_empty() {
                Cow::Borrowed("marker-line")
            } else {
                Cow::Owned(format!("marker-line {}", self.separator_classes))
            };
            Html::view_element(
                "Stack",
                vec![
                    ("id".into(), format!("{}-line-{side}", self.name).into()),
                    ("class".into(), line_class.into()),
                ],
                false,
            )
        };
        if self.variant == MarkerVariant::Separator
            && matches!(self.alignment, MarkerAlignment::Center | MarkerAlignment::End)
        {
            view.children.push(line("before"));
        }
        view.children.extend(icon.or(loading_indicator));
        view.children.push(content);
        if let Some(trailing) = &self.trailing {
            view.children.push((**trailing).clone());
        }
        if self.variant == MarkerVariant::Separator
            && matches!(self.alignment, MarkerAlignment::Start | MarkerAlignment::Center)
        {
            view.children.push(line("after"));
        }
        view
    }
}

pub(super) fn set_text(element: &mut Html, text: HtmlText) {
    element.children.push(Html {
        text: Some(text),
        ..Html::new()
    });
}

/// A named value in a bar chart.
#[derive(Clone, Debug)]
pub struct BarValue {
    name: Cow<'static, str>,
    label: HtmlText,
    value: i64,
}

impl BarValue {
    /// Set the value name, visible label, and signed count.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>, value: i64) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            value,
        }
    }
}

/// A named bar chart with visible and accessible values.
#[derive(Clone, Debug)]
pub struct BarChart {
    name: Cow<'static, str>,
    summary_name: Cow<'static, str>,
    summary: HtmlText,
    origin: BarOrigin,
    fill: BarFill,
    rounded: bool,
    shades: Vec<u32>,
    axis_minimum: Option<i64>,
    axis_maximum: i64,
    tip_radii: Option<[f32; 2]>,
}

impl BarChart {
    /// Set the chart name and the readable summary.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        summary_name: impl Into<Cow<'static, str>>,
        summary: impl Into<HtmlText>,
    ) -> Self {
        Self {
            name: name.into(),
            summary_name: summary_name.into(),
            summary: summary.into(),
            origin: BarOrigin::Left,
            fill: BarFill::Solid,
            rounded: false,
            shades: Vec::new(),
            axis_minimum: None,
            axis_maximum: 0,
            tip_radii: None,
        }
    }

    /// Set the origin, color transition and corner shape of each bar.
    #[must_use]
    pub fn with_style(mut self, origin: BarOrigin, fill: BarFill, rounded: bool) -> Self {
        self.origin = origin;
        self.fill = fill;
        self.rounded = rounded;
        self
    }

    /// Repeat the given red, green, blue and alpha colors in category order.
    /// An empty list keeps the default sign colors.
    #[must_use]
    pub fn with_bar_palette(mut self, shades: Vec<u32>) -> Self {
        self.shades = shades;
        self
    }

    /// Reserve a range on both sides of zero. Larger values still extend it.
    /// Reject limits that do not place zero strictly inside the range.
    #[must_use]
    pub fn with_signed_axis(mut self, minimum: i64, maximum: i64) -> Option<Self> {
        if minimum >= 0 || maximum <= 0 {
            return None;
        }
        self.axis_minimum = Some(minimum);
        self.axis_maximum = maximum;
        Some(self)
    }

    /// Extend the positive axis to at least this value. Never clip larger values.
    #[must_use]
    pub fn with_axis_maximum(mut self, maximum: i64) -> Self {
        self.axis_maximum = maximum;
        self
    }

    /// Round only the free ends of solid bars. The radii are fractions of the
    /// drawing length and breadth. Full corner rounding takes precedence.
    #[must_use]
    pub fn with_round_tips(mut self, length: f32, breadth: f32) -> Self {
        self.tip_radii = (length.is_finite() && breadth.is_finite() && length > 0. && breadth > 0.)
            .then_some([length, breadth]);
        self
    }

    /// Render signed bars around zero and preserve their readable values.
    #[must_use]
    pub fn render(&self, values: &[BarValue]) -> Html {
        let mut root = Html::view_element(
            "Stack",
            vec![("id".into(), self.name.clone().into())],
            false,
        );
        let mut summary = Html::view_element(
            "Text",
            vec![("id".into(), self.summary_name.clone().into())],
            false,
        );
        set_text(&mut summary, self.summary.clone());
        let minimum = values
            .iter()
            .map(|bar| bar.value)
            .min()
            .unwrap_or(0)
            .min(self.axis_minimum.unwrap_or(0));
        let maximum = values
            .iter()
            .map(|bar| bar.value)
            .max()
            .unwrap_or(0)
            .max(self.axis_maximum)
            .max(0);
        for bar in values {
            set_text(&mut summary, ". ".into());
            set_text(&mut summary, bar.label.clone());
            set_text(&mut summary, format!(": {}", bar.value).into());
        }
        root.children.push(summary);
        if let Some(scale) = LinearScale::new(bar_value(minimum), bar_value(maximum)) {
            let marks = bar_marks(self, values, scale);
            root.children
                .push(drawing_surface(&self.name, DrawingFit::Stretch, marks));
        }
        let range = u128::from(minimum.unsigned_abs()) + u128::from(maximum.unsigned_abs());
        for bar in values {
            let mut row = Html::view_element("Stack", vec![], false);
            let mut value =
                Html::view_element("Text", vec![("id".into(), bar.name.clone().into())], false);
            set_text(&mut value, bar.label.clone());
            set_text(&mut value, format!(": {}", bar.value).into());
            row.children.push(value);
            if let Some(zero) = (u128::from(minimum.unsigned_abs()) * 10_000).checked_div(range) {
                let width = u128::from(bar.value.unsigned_abs()) * 10_000 / range;
                let inset = if bar.value < 0 { zero - width } else { zero };
                let color = if bar.value < 0 {
                    "chart-bar-negative"
                } else {
                    "chart-bar-positive"
                };
                let mut track =
                    Html::view_element("Stack", vec![("axis".into(), "horizontal".into())], false);
                track
                    .children
                    .extend([bar_part(inset, "chart-bar-inset"), bar_part(width, color)]);
                row.children.push(track);
            }
            root.children.push(row);
        }
        root
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "The linear scale accepts double precision values. Text labels keep the exact integer"
)]
fn bar_value(value: i64) -> f64 {
    value as f64
}

fn bar_marks(chart: &BarChart, values: &[BarValue], scale: LinearScale) -> Vec<DrawingMark> {
    let zero = coordinate(scale.fraction(0.0).unwrap_or(0.0));
    let count = drawing_index(values.len());
    let mut marks = Vec::new();
    for (index, bar) in values.iter().enumerate() {
        if bar.value == 0 {
            continue;
        }
        let Some(end) = scale.fraction(bar_value(bar.value)) else {
            continue;
        };
        let row = drawing_index(index);
        variants::BarGeometry {
            start: [zero, (row + 0.2) / count],
            end: [coordinate(end), (row + 0.8) / count],
            tip_radii: chart.tip_radii,
            color: if let Some(index) = index.checked_rem(chart.shades.len()) {
                chart.shades[index]
            } else if bar.value < 0 {
                0xBC49_3AFF
            } else {
                0x3574_B9FF
            },
            index,
        }
        .paint(
            bar.name.to_string(),
            chart.origin,
            chart.fill,
            chart.rounded,
            &mut marks,
        );
    }
    marks
}

pub(super) fn polygon(
    name: String,
    color: u32,
    stroke_width: f32,
    points: &[[f32; 2]],
) -> DrawingMark {
    let commands = points
        .iter()
        .enumerate()
        .map(|(index, &point)| {
            if index == 0 {
                DrawingCommand::Move(point)
            } else {
                DrawingCommand::Line(point)
            }
        })
        .chain(core::iter::once(DrawingCommand::Close))
        .collect();
    DrawingMark {
        name,
        color,
        stroke_width,
        commands,
    }
}

pub(super) fn drawing_surface(name: &str, fit: DrawingFit, marks: Vec<DrawingMark>) -> Html {
    let drawing = Drawing { fit, marks };
    Html::view_element(
        "DrawingSurface",
        vec![
            ("id".into(), format!("{name}-plot").into()),
            ("width".into(), "100%".into()),
            ("height".into(), "180".into()),
            ("drawing".into(), drawing.to_attribute().into()),
        ],
        false,
    )
}

pub(super) fn datum_mark(name: String, color: u32, [x, y]: [f32; 2]) -> DrawingMark {
    let radius = 0.012;
    polygon(
        name,
        color,
        0.0,
        &[
            [(x - radius).max(0.0), y],
            [x, (y - radius).max(0.0)],
            [(x + radius).min(1.0), y],
            [x, (y + radius).min(1.0)],
        ],
    )
}

fn bar_part(hundredths: u128, class: &'static str) -> Html {
    Html::view_element(
        "Stack",
        vec![
            (
                "width".into(),
                format!("{}.{:02}%", hundredths / 100, hundredths % 100).into(),
            ),
            ("class".into(), class.into()),
        ],
        false,
    )
}

/// One axis in a radar chart, with a direction relative to the chart center.
#[derive(Clone, Debug)]
pub struct RadarAxis {
    name: Cow<'static, str>,
    label: HtmlText,
    direction: [f64; 2],
    maximum: NonZeroU32,
}

impl RadarAxis {
    /// Set an axis endpoint in the normalized chart coordinate range.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        direction: [f64; 2],
        maximum: NonZeroU32,
    ) -> Option<Self> {
        if !direction
            .iter()
            .all(|component| (-1.0..=1.0).contains(component))
            || direction
                .iter()
                .all(|component| component.classify() == core::num::FpCategory::Zero)
        {
            return None;
        }
        Some(Self {
            name: name.into(),
            label: label.into(),
            direction,
            maximum,
        })
    }
}

/// The values for one named radar series, in axis order.
#[derive(Clone, Debug)]
pub struct RadarSeries {
    name: Cow<'static, str>,
    label: HtmlText,
    values: Vec<u32>,
    ink: Option<(u32, Option<u32>)>,
}

impl RadarSeries {
    /// Set the stable series name, its display label, and the axis values.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        values: Vec<u32>,
    ) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            values,
            ink: None,
        }
    }

    /// Choose the outline and optional fill as red, green, blue and alpha bytes.
    #[must_use]
    pub fn with_colors(mut self, stroke: u32, fill: Option<u32>) -> Self {
        self.ink = Some((stroke, fill));
        self
    }
}

#[derive(Clone, Debug)]
struct RadarGrid {
    radius: f64,
    pixel: f32,
    levels: u8,
    color: u32,
}

impl RadarGrid {
    fn draw(&self, name: &str, axes: &[RadarAxis], marks: &mut Vec<DrawingMark>) {
        let scaled = |axis: &RadarAxis, fraction: f64| {
            axis.direction
                .map(|v| coordinate(0.5 + v * self.radius * fraction))
        };
        for level in 0..self.levels {
            let fraction = f64::from(level + 1) / f64::from(self.levels);
            let ring = axes
                .iter()
                .map(|axis| scaled(axis, fraction))
                .collect::<Vec<_>>();
            marks.push(polygon(
                format!("{name}-ring-{level}"),
                self.color,
                self.pixel,
                &ring,
            ));
        }
        for (index, axis) in axes.iter().enumerate() {
            marks.push(DrawingMark {
                name: format!("{name}-axis-{index}"),
                color: self.color,
                stroke_width: self.pixel,
                commands: vec![
                    DrawingCommand::Move([0.5, 0.5]),
                    DrawingCommand::Line(scaled(axis, 1.)),
                ],
            });
        }
    }
}

/// A radar chart with ordered axes and named series values.
#[derive(Clone, Debug)]
pub struct RadarChart {
    name: Cow<'static, str>,
    axes: Vec<RadarAxis>,
    style: RadarStyle,
    grid: Option<RadarGrid>,
}

impl RadarChart {
    /// Set the chart name and the order of its axes.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, axes: Vec<RadarAxis>) -> Self {
        Self {
            name: name.into(),
            axes,
            style: RadarStyle::Outline,
            grid: None,
        }
    }

    /// Size a concentric polygon grid for a square field in logical pixels.
    /// Return no chart if the grid does not fit or has fewer than three axes.
    #[must_use]
    pub fn with_grid(mut self, side: u16, radius: f64, levels: u8, color: u32) -> Option<Self> {
        if self.axes.len() < 3 || levels == 0 || !(radius > 0. && radius <= f64::from(side) / 2.) {
            return None;
        }
        self.grid = Some(RadarGrid {
            radius: radius / f64::from(side),
            pixel: 1. / f32::from(side),
            levels,
            color,
        });
        Some(self)
    }

    /// Choose the fill and point style of each series.
    #[must_use]
    pub fn with_style(mut self, style: RadarStyle) -> Self {
        self.style = style;
        self
    }

    /// Find the series vertices in chart coordinates and clamp each value to its axis.
    #[must_use]
    pub fn vertices(&self, series: &RadarSeries) -> Vec<[f64; 2]> {
        self.axes
            .iter()
            .zip(&series.values)
            .map(|(axis, &value)| {
                let maximum = axis.maximum.get();
                let fraction = f64::from(value.min(maximum)) / f64::from(maximum);
                axis.direction.map(|component| component * fraction)
            })
            .collect()
    }

    /// Render each axis value under its series so readers can compare the data without hover.
    #[must_use]
    pub fn render(&self, series: &[RadarSeries]) -> Html {
        let mut root = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("class".into(), "chart-radar".into()),
            ],
            false,
        );
        let mut marks = Vec::new();
        if let Some(grid) = &self.grid {
            grid.draw(&self.name, &self.axes, &mut marks);
        }
        for (index, row) in series.iter().enumerate() {
            self.draw_series(index, row, &mut marks);
        }
        root.children
            .push(drawing_surface(&self.name, DrawingFit::Contain, marks));
        let mut summary = Html::view_element(
            "Text",
            vec![("id".into(), format!("{}-summary", self.name).into())],
            false,
        );
        for series in series {
            let mut row = Html::view_element(
                "Stack",
                vec![
                    ("id".into(), series.name.clone().into()),
                    ("a11y_label".into(), series.label.clone()),
                ],
                false,
            );
            set_text(&mut summary, series.label.clone());
            for (axis, value) in self.axes.iter().zip(&series.values) {
                let name = format!("{}-{}", series.name, axis.name);
                let mut point = Html::view_element("Text", vec![("id".into(), name.into())], false);
                set_text(&mut point, axis.label.clone());
                set_text(&mut point, format!(": {value}").into());
                row.children.push(point);
                set_text(&mut summary, ". ".into());
                set_text(&mut summary, axis.label.clone());
                set_text(&mut summary, format!(": {value}").into());
            }
            set_text(&mut summary, ". ".into());
            root.children.push(row);
        }
        root.children.push(summary);
        root
    }
    fn draw_series(&self, index: usize, series: &RadarSeries, marks: &mut Vec<DrawingMark>) {
        let radius = self.grid.as_ref().map_or(0.46, |grid| grid.radius);
        let width = self.grid.as_ref().map_or(0.015, |grid| grid.pixel * 2.);
        let points = self
            .vertices(series)
            .into_iter()
            .map(|[x, y]| [coordinate(0.5 + x * radius), coordinate(0.5 + y * radius)])
            .collect::<Vec<_>>();
        let colors = [0x3574_B9FF, 0xBC49_3AFF, 0x2C79_56FF, 0x8A58_A9FF];
        let default = colors[index % colors.len()];
        let (color, fill) = series.ink.unwrap_or_else(|| {
            (
                default,
                (self.style == RadarStyle::Filled).then_some(default & 0xffff_ff50),
            )
        });
        if points.len() >= 3 {
            if let Some(fill) = fill {
                marks.push(polygon(format!("{}-fill", series.name), fill, 0., &points));
            }
            marks.push(polygon(series.name.to_string(), color, width, &points));
        }
        marks.extend(points.into_iter().zip(&self.axes).map(|(point, axis)| {
            let name = format!("{}-{}", series.name, axis.name);
            match self.style {
                RadarStyle::Dots => match &self.grid {
                    Some(grid) => variants::sized_dot(name, color, point, grid.pixel * 4.),
                    None => variants::dot(name, color, point),
                },
                _ if self.grid.is_some() => datum_mark(name, color & 0xffff_ff00, point),
                RadarStyle::LinesOnly => datum_mark(name, 0, point),
                _ => datum_mark(name, color, point),
            }
        }));
    }
}
