//! Pre-compiled native theme tables and zero-allocation value evaluation.
//!
//! This module compiles class style maps into typed keys, typed values, and
//! postfix calculation bytecode. Native renderers look up classes in constant
//! time without runtime string parsing or sorting.

pub use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::cmp::Ordering;

#[cfg(feature = "native-manifest")]
use crate::utilities::NativeStyleValues;

/// Eight-bit red, green, blue, and alpha color channels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rgba8 {
    /// Red channel value from 0 to 255.
    pub r: u8,
    /// Green channel value from 0 to 255.
    pub g: u8,
    /// Blue channel value from 0 to 255.
    pub b: u8,
    /// Alpha channel value from 0 to 255.
    pub a: u8,
}

impl Rgba8 {
    /// Create a color from four eight-bit channels.
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Create an opaque color from three eight-bit channels.
    #[must_use]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Pack the color channels into a big-endian 32-bit integer (`0xRRGGBBAA`).
    #[must_use]
    pub const fn to_u32(self) -> u32 {
        u32::from_be_bytes([self.r, self.g, self.b, self.a])
    }

    /// Parse a `#rgb`, `#rgba`, `#rrggbb`, or `#rrggbbaa` hexadecimal color.
    #[must_use]
    pub fn parse_hex(raw: &str) -> Option<Self> {
        let hex = raw.trim().strip_prefix('#')?;
        let bytes = hex.as_bytes();
        match bytes.len() {
            3 => {
                let r = parse_nibble(bytes[0])?;
                let g = parse_nibble(bytes[1])?;
                let b = parse_nibble(bytes[2])?;
                Some(Self::rgb(r * 17, g * 17, b * 17))
            }
            4 => {
                let r = parse_nibble(bytes[0])?;
                let g = parse_nibble(bytes[1])?;
                let b = parse_nibble(bytes[2])?;
                let a = parse_nibble(bytes[3])?;
                Some(Self::new(r * 17, g * 17, b * 17, a * 17))
            }
            6 => Some(Self::rgb(
                parse_hex_byte(bytes[0], bytes[1])?,
                parse_hex_byte(bytes[2], bytes[3])?,
                parse_hex_byte(bytes[4], bytes[5])?,
            )),
            8 => Some(Self::new(
                parse_hex_byte(bytes[0], bytes[1])?,
                parse_hex_byte(bytes[2], bytes[3])?,
                parse_hex_byte(bytes[4], bytes[5])?,
                parse_hex_byte(bytes[6], bytes[7])?,
            )),
            _ => None,
        }
    }
}

fn parse_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn parse_hex_byte(hi: u8, lo: u8) -> Option<u8> {
    Some((parse_nibble(hi)? << 4) | parse_nibble(lo)?)
}

/// Known Cascading Style Sheets (CSS) and native theme property names.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum KnownProp {
    /// `accent-color`
    AccentColor,
    /// `active-background`
    ActiveBackground,
    /// `align-items`
    AlignItems,
    /// `align-self`
    AlignSelf,
    /// `background`
    Background,
    /// `background-color`
    BackgroundColor,
    /// `bar-corners`
    BarCorners,
    /// `bar-end-color`
    BarEndColor,
    /// `bar-gradient`
    BarGradient,
    /// `bar-radius`
    BarRadius,
    /// `border-bottom-width`
    BorderBottomWidth,
    /// `border-color`
    BorderColor,
    /// `border-left-width`
    BorderLeftWidth,
    /// `border-radius`
    BorderRadius,
    /// `border-radius-bottom`
    BorderRadiusBottom,
    /// `border-radius-left`
    BorderRadiusLeft,
    /// `border-radius-right`
    BorderRadiusRight,
    /// `border-radius-top`
    BorderRadiusTop,
    /// `border-right-width`
    BorderRightWidth,
    /// `border-style`
    BorderStyle,
    /// `border-top-width`
    BorderTopWidth,
    /// `border-width`
    BorderWidth,
    /// `bottom`
    Bottom,
    /// `box-shadow`
    BoxShadow,
    /// `button-icon`
    ButtonIcon,
    /// `button-style`
    ButtonStyle,
    /// `button-symbol`
    ButtonSymbol,
    /// `caret-color`
    CaretColor,
    /// `carousel-arrow-offset`
    CarouselArrowOffset,
    /// `checkbox-icon`
    CheckboxIcon,
    /// `checkbox-mixed-icon`
    CheckboxMixedIcon,
    /// `clipboard-confirmation-icon`
    ClipboardConfirmationIcon,
    /// `clipboard-confirmation-ms`
    ClipboardConfirmationMs,
    /// `clipboard-icon-name`
    ClipboardIconName,
    /// `clipboard-notification-ms`
    ClipboardNotificationMs,
    /// `clipboard-notification-name`
    ClipboardNotificationName,
    /// `color`
    Color,
    /// `compact-max-width`
    CompactMaxWidth,
    /// `dismiss-action`
    DismissAction,
    /// `display`
    Display,
    /// `dot-color`
    DotColor,
    /// `dot-radius`
    DotRadius,
    /// `dot-spacing`
    DotSpacing,
    /// `drawing-color`
    DrawingColor,
    /// `drawing-grid-color`
    DrawingGridColor,
    /// `fill-border-darken`
    FillBorderDarken,
    /// `fill-height`
    FillHeight,
    /// `fill-height-wide`
    FillHeightWide,
    /// `fill-width`
    FillWidth,
    /// `flex-basis`
    FlexBasis,
    /// `flex-direction`
    FlexDirection,
    /// `flex-grow`
    FlexGrow,
    /// `flex-shrink`
    FlexShrink,
    /// `flex-wrap`
    FlexWrap,
    /// `flow-decline-color`
    FlowDeclineColor,
    /// `flow-growth-color`
    FlowGrowthColor,
    /// `flow-muted-color`
    FlowMutedColor,
    /// `flow-text-color`
    FlowTextColor,
    /// `focus-on-dismiss`
    FocusOnDismiss,
    /// `focus-on-hide`
    FocusOnHide,
    /// `font-family`
    FontFamily,
    /// `font-size`
    FontSize,
    /// `font-size-narrow`
    FontSizeNarrow,
    /// `font-variant-numeric`
    FontVariantNumeric,
    /// `font-weight`
    FontWeight,
    /// `gap`
    Gap,
    /// `grid-columns`
    GridColumns,
    /// `grid-columns-large`
    GridColumnsLarge,
    /// `grid-columns-medium`
    GridColumnsMedium,
    /// `grid-columns-wide`
    GridColumnsWide,
    /// `group-hover-background`
    GroupHoverBackground,
    /// `height`
    Height,
    /// `hide-below-wide`
    HideBelowWide,
    /// `hide-disabled`
    HideDisabled,
    /// `hide-wide`
    HideWide,
    /// `hover-background`
    HoverBackground,
    /// `justify-content`
    JustifyContent,
    /// `keep-button-palette`
    KeepButtonPalette,
    /// `layout`
    Layout,
    /// `layout-below-wide`
    LayoutBelowWide,
    /// `layout-narrow`
    LayoutNarrow,
    /// `left`
    Left,
    /// `letter-spacing`
    LetterSpacing,
    /// `line-height`
    LineHeight,
    /// `margin`
    Margin,
    /// `margin-bottom`
    MarginBottom,
    /// `margin-horizontal`
    MarginHorizontal,
    /// `margin-inline-start`
    MarginInlineStart,
    /// `margin-left`
    MarginLeft,
    /// `margin-right`
    MarginRight,
    /// `margin-top`
    MarginTop,
    /// `margin-vertical`
    MarginVertical,
    /// `max-height`
    MaxHeight,
    /// `max-width`
    MaxWidth,
    /// `menu-checked-symbol`
    MenuCheckedSymbol,
    /// `min-height`
    MinHeight,
    /// `min-width`
    MinWidth,
    /// `min-width-wide`
    MinWidthWide,
    /// `modal-margin`
    ModalMargin,
    /// `modal-overlay`
    ModalOverlay,
    /// `modal-top-share`
    ModalTopShare,
    /// `navigation-title`
    NavigationTitle,
    /// `object-fit`
    ObjectFit,
    /// `opacity`
    Opacity,
    /// `overflow`
    Overflow,
    /// `padding`
    Padding,
    /// `padding-bottom`
    PaddingBottom,
    /// `padding-horizontal`
    PaddingHorizontal,
    /// `padding-left`
    PaddingLeft,
    /// `padding-narrow`
    PaddingNarrow,
    /// `padding-right`
    PaddingRight,
    /// `padding-top`
    PaddingTop,
    /// `padding-vertical`
    PaddingVertical,
    /// `placeholder-color`
    PlaceholderColor,
    /// `plot-dot-radius`
    PlotDotRadius,
    /// `plot-grid-axis`
    PlotGridAxis,
    /// `plot-grid-axis-color`
    PlotGridAxisColor,
    /// `plot-grid-bottom`
    PlotGridBottom,
    /// `plot-grid-color`
    PlotGridColor,
    /// `plot-grid-dashed`
    PlotGridDashed,
    /// `plot-grid-direction`
    PlotGridDirection,
    /// `plot-grid-intervals`
    PlotGridIntervals,
    /// `plot-grid-top`
    PlotGridTop,
    /// `plot-inset-bottom`
    PlotInsetBottom,
    /// `plot-inset-left`
    PlotInsetLeft,
    /// `plot-inset-top`
    PlotInsetTop,
    /// `plot-stroke-width`
    PlotStrokeWidth,
    /// `position`
    Position,
    /// `press-shadow`
    PressShadow,
    /// `preview`
    Preview,
    /// `radio-checked-symbol`
    RadioCheckedSymbol,
    /// `reveal-selected-row`
    RevealSelectedRow,
    /// `ribbon-alpha`
    RibbonAlpha,
    /// `ribbon-faded-alpha`
    RibbonFadedAlpha,
    /// `right`
    Right,
    /// `scroll-axis-only`
    ScrollAxisOnly,
    /// `scroll-direction`
    ScrollDirection,
    /// `scroll-fade`
    ScrollFade,
    /// `scroll-fade-color`
    ScrollFadeColor,
    /// `scroll-sizing`
    ScrollSizing,
    /// `search-icon`
    SearchIcon,
    /// `searchable-field`
    SearchableField,
    /// `section-style`
    SectionStyle,
    /// `shimmer-color`
    ShimmerColor,
    /// `shimmer-direction`
    ShimmerDirection,
    /// `shimmer-spread`
    ShimmerSpread,
    /// `stack-band-limit`
    StackBandLimit,
    /// `text-align`
    TextAlign,
    /// `text-overflow`
    TextOverflow,
    /// `top`
    Top,
    /// `top-rule-color`
    TopRuleColor,
    /// `top-rule-width`
    TopRuleWidth,
    /// `transition-duration`
    TransitionDuration,
    /// `underline`
    Underline,
    /// `visibility`
    Visibility,
    /// `visually-hidden`
    VisuallyHidden,
    /// `width`
    Width,
    /// `width-percent`
    WidthPercent,
    /// `width-share`
    WidthShare,
    /// `width-wide`
    WidthWide,
    /// `window-appearance`
    WindowAppearance,
}

impl KnownProp {
    /// Return the application specificity tier for this property.
    ///
    /// Shorthand properties return 0. Responsive overrides return 1.
    /// Axis overrides return 2. Directional overrides return 3.
    #[must_use]
    pub const fn specificity(self) -> u8 {
        match self {
            Self::PaddingNarrow | Self::FontSizeNarrow | Self::WidthWide | Self::MinWidthWide => 1,
            Self::PaddingHorizontal
            | Self::PaddingVertical
            | Self::MarginHorizontal
            | Self::MarginVertical
            | Self::BorderRadiusTop
            | Self::BorderRadiusBottom
            | Self::BorderRadiusLeft
            | Self::BorderRadiusRight => 2,
            Self::PaddingTop
            | Self::PaddingRight
            | Self::PaddingBottom
            | Self::PaddingLeft
            | Self::MarginTop
            | Self::MarginRight
            | Self::MarginBottom
            | Self::MarginLeft
            | Self::BorderTopWidth
            | Self::BorderRightWidth
            | Self::BorderBottomWidth
            | Self::BorderLeftWidth
            | Self::TopRuleWidth => 3,
            _ => 0,
        }
    }

    /// Look up a known property by its canonical kebab-case name.
    #[allow(clippy::too_many_lines)]
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "accent-color" => Some(Self::AccentColor),
            "active-background" => Some(Self::ActiveBackground),
            "align-items" => Some(Self::AlignItems),
            "align-self" => Some(Self::AlignSelf),
            "background" => Some(Self::Background),
            "background-color" => Some(Self::BackgroundColor),
            "bar-corners" => Some(Self::BarCorners),
            "bar-end-color" => Some(Self::BarEndColor),
            "bar-gradient" => Some(Self::BarGradient),
            "bar-radius" => Some(Self::BarRadius),
            "border-bottom-width" => Some(Self::BorderBottomWidth),
            "border-color" => Some(Self::BorderColor),
            "border-left-width" => Some(Self::BorderLeftWidth),
            "border-radius" => Some(Self::BorderRadius),
            "border-radius-bottom" => Some(Self::BorderRadiusBottom),
            "border-radius-left" => Some(Self::BorderRadiusLeft),
            "border-radius-right" => Some(Self::BorderRadiusRight),
            "border-radius-top" => Some(Self::BorderRadiusTop),
            "border-right-width" => Some(Self::BorderRightWidth),
            "border-style" => Some(Self::BorderStyle),
            "border-top-width" => Some(Self::BorderTopWidth),
            "border-width" => Some(Self::BorderWidth),
            "bottom" => Some(Self::Bottom),
            "box-shadow" => Some(Self::BoxShadow),
            "button-icon" => Some(Self::ButtonIcon),
            "button-style" => Some(Self::ButtonStyle),
            "button-symbol" => Some(Self::ButtonSymbol),
            "caret-color" => Some(Self::CaretColor),
            "carousel-arrow-offset" => Some(Self::CarouselArrowOffset),
            "checkbox-icon" => Some(Self::CheckboxIcon),
            "checkbox-mixed-icon" => Some(Self::CheckboxMixedIcon),
            "clipboard-confirmation-icon" => Some(Self::ClipboardConfirmationIcon),
            "clipboard-confirmation-ms" => Some(Self::ClipboardConfirmationMs),
            "clipboard-icon-name" => Some(Self::ClipboardIconName),
            "clipboard-notification-ms" => Some(Self::ClipboardNotificationMs),
            "clipboard-notification-name" => Some(Self::ClipboardNotificationName),
            "color" => Some(Self::Color),
            "compact-max-width" => Some(Self::CompactMaxWidth),
            "dismiss-action" => Some(Self::DismissAction),
            "display" => Some(Self::Display),
            "dot-color" => Some(Self::DotColor),
            "dot-radius" => Some(Self::DotRadius),
            "dot-spacing" => Some(Self::DotSpacing),
            "drawing-color" => Some(Self::DrawingColor),
            "drawing-grid-color" => Some(Self::DrawingGridColor),
            "fill-border-darken" => Some(Self::FillBorderDarken),
            "fill-height" => Some(Self::FillHeight),
            "fill-height-wide" => Some(Self::FillHeightWide),
            "fill-width" => Some(Self::FillWidth),
            "flex-basis" => Some(Self::FlexBasis),
            "flex-direction" => Some(Self::FlexDirection),
            "flex-grow" => Some(Self::FlexGrow),
            "flex-shrink" => Some(Self::FlexShrink),
            "flex-wrap" => Some(Self::FlexWrap),
            "flow-decline-color" => Some(Self::FlowDeclineColor),
            "flow-growth-color" => Some(Self::FlowGrowthColor),
            "flow-muted-color" => Some(Self::FlowMutedColor),
            "flow-text-color" => Some(Self::FlowTextColor),
            "focus-on-dismiss" => Some(Self::FocusOnDismiss),
            "focus-on-hide" => Some(Self::FocusOnHide),
            "font-family" => Some(Self::FontFamily),
            "font-size" => Some(Self::FontSize),
            "font-size-narrow" => Some(Self::FontSizeNarrow),
            "font-variant-numeric" => Some(Self::FontVariantNumeric),
            "font-weight" => Some(Self::FontWeight),
            "gap" => Some(Self::Gap),
            "grid-columns" => Some(Self::GridColumns),
            "grid-columns-large" => Some(Self::GridColumnsLarge),
            "grid-columns-medium" => Some(Self::GridColumnsMedium),
            "grid-columns-wide" => Some(Self::GridColumnsWide),
            "group-hover-background" => Some(Self::GroupHoverBackground),
            "height" => Some(Self::Height),
            "hide-below-wide" => Some(Self::HideBelowWide),
            "hide-disabled" => Some(Self::HideDisabled),
            "hide-wide" => Some(Self::HideWide),
            "hover-background" => Some(Self::HoverBackground),
            "justify-content" => Some(Self::JustifyContent),
            "keep-button-palette" => Some(Self::KeepButtonPalette),
            "layout" => Some(Self::Layout),
            "layout-below-wide" => Some(Self::LayoutBelowWide),
            "layout-narrow" => Some(Self::LayoutNarrow),
            "left" => Some(Self::Left),
            "letter-spacing" => Some(Self::LetterSpacing),
            "line-height" => Some(Self::LineHeight),
            "margin" => Some(Self::Margin),
            "margin-bottom" => Some(Self::MarginBottom),
            "margin-horizontal" => Some(Self::MarginHorizontal),
            "margin-inline-start" => Some(Self::MarginInlineStart),
            "margin-left" => Some(Self::MarginLeft),
            "margin-right" => Some(Self::MarginRight),
            "margin-top" => Some(Self::MarginTop),
            "margin-vertical" => Some(Self::MarginVertical),
            "max-height" => Some(Self::MaxHeight),
            "max-width" => Some(Self::MaxWidth),
            "menu-checked-symbol" => Some(Self::MenuCheckedSymbol),
            "min-height" => Some(Self::MinHeight),
            "min-width" => Some(Self::MinWidth),
            "min-width-wide" => Some(Self::MinWidthWide),
            "modal-margin" => Some(Self::ModalMargin),
            "modal-overlay" => Some(Self::ModalOverlay),
            "modal-top-share" => Some(Self::ModalTopShare),
            "navigation-title" => Some(Self::NavigationTitle),
            "object-fit" => Some(Self::ObjectFit),
            "opacity" => Some(Self::Opacity),
            "overflow" => Some(Self::Overflow),
            "padding" => Some(Self::Padding),
            "padding-bottom" => Some(Self::PaddingBottom),
            "padding-horizontal" => Some(Self::PaddingHorizontal),
            "padding-left" => Some(Self::PaddingLeft),
            "padding-narrow" => Some(Self::PaddingNarrow),
            "padding-right" => Some(Self::PaddingRight),
            "padding-top" => Some(Self::PaddingTop),
            "padding-vertical" => Some(Self::PaddingVertical),
            "placeholder-color" => Some(Self::PlaceholderColor),
            "plot-dot-radius" => Some(Self::PlotDotRadius),
            "plot-grid-axis" => Some(Self::PlotGridAxis),
            "plot-grid-axis-color" => Some(Self::PlotGridAxisColor),
            "plot-grid-bottom" => Some(Self::PlotGridBottom),
            "plot-grid-color" => Some(Self::PlotGridColor),
            "plot-grid-dashed" => Some(Self::PlotGridDashed),
            "plot-grid-direction" => Some(Self::PlotGridDirection),
            "plot-grid-intervals" => Some(Self::PlotGridIntervals),
            "plot-grid-top" => Some(Self::PlotGridTop),
            "plot-inset-bottom" => Some(Self::PlotInsetBottom),
            "plot-inset-left" => Some(Self::PlotInsetLeft),
            "plot-inset-top" => Some(Self::PlotInsetTop),
            "plot-stroke-width" => Some(Self::PlotStrokeWidth),
            "position" => Some(Self::Position),
            "press-shadow" => Some(Self::PressShadow),
            "preview" => Some(Self::Preview),
            "radio-checked-symbol" => Some(Self::RadioCheckedSymbol),
            "reveal-selected-row" => Some(Self::RevealSelectedRow),
            "ribbon-alpha" => Some(Self::RibbonAlpha),
            "ribbon-faded-alpha" => Some(Self::RibbonFadedAlpha),
            "right" => Some(Self::Right),
            "scroll-axis-only" => Some(Self::ScrollAxisOnly),
            "scroll-direction" => Some(Self::ScrollDirection),
            "scroll-fade" => Some(Self::ScrollFade),
            "scroll-fade-color" => Some(Self::ScrollFadeColor),
            "scroll-sizing" => Some(Self::ScrollSizing),
            "search-icon" => Some(Self::SearchIcon),
            "searchable-field" => Some(Self::SearchableField),
            "section-style" => Some(Self::SectionStyle),
            "shimmer-color" => Some(Self::ShimmerColor),
            "shimmer-direction" => Some(Self::ShimmerDirection),
            "shimmer-spread" => Some(Self::ShimmerSpread),
            "stack-band-limit" => Some(Self::StackBandLimit),
            "text-align" => Some(Self::TextAlign),
            "text-overflow" => Some(Self::TextOverflow),
            "top" => Some(Self::Top),
            "top-rule-color" => Some(Self::TopRuleColor),
            "top-rule-width" => Some(Self::TopRuleWidth),
            "transition-duration" => Some(Self::TransitionDuration),
            "underline" => Some(Self::Underline),
            "visibility" => Some(Self::Visibility),
            "visually-hidden" => Some(Self::VisuallyHidden),
            "width" => Some(Self::Width),
            "width-percent" => Some(Self::WidthPercent),
            "width-share" => Some(Self::WidthShare),
            "width-wide" => Some(Self::WidthWide),
            "window-appearance" => Some(Self::WindowAppearance),
            _ => None,
        }
    }

    /// Return the canonical kebab-case name of this property.
    #[allow(clippy::too_many_lines)]
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AccentColor => "accent-color",
            Self::ActiveBackground => "active-background",
            Self::AlignItems => "align-items",
            Self::AlignSelf => "align-self",
            Self::Background => "background",
            Self::BackgroundColor => "background-color",
            Self::BarCorners => "bar-corners",
            Self::BarEndColor => "bar-end-color",
            Self::BarGradient => "bar-gradient",
            Self::BarRadius => "bar-radius",
            Self::BorderBottomWidth => "border-bottom-width",
            Self::BorderColor => "border-color",
            Self::BorderLeftWidth => "border-left-width",
            Self::BorderRadius => "border-radius",
            Self::BorderRadiusBottom => "border-radius-bottom",
            Self::BorderRadiusLeft => "border-radius-left",
            Self::BorderRadiusRight => "border-radius-right",
            Self::BorderRadiusTop => "border-radius-top",
            Self::BorderRightWidth => "border-right-width",
            Self::BorderStyle => "border-style",
            Self::BorderTopWidth => "border-top-width",
            Self::BorderWidth => "border-width",
            Self::Bottom => "bottom",
            Self::BoxShadow => "box-shadow",
            Self::ButtonIcon => "button-icon",
            Self::ButtonStyle => "button-style",
            Self::ButtonSymbol => "button-symbol",
            Self::CaretColor => "caret-color",
            Self::CarouselArrowOffset => "carousel-arrow-offset",
            Self::CheckboxIcon => "checkbox-icon",
            Self::CheckboxMixedIcon => "checkbox-mixed-icon",
            Self::ClipboardConfirmationIcon => "clipboard-confirmation-icon",
            Self::ClipboardConfirmationMs => "clipboard-confirmation-ms",
            Self::ClipboardIconName => "clipboard-icon-name",
            Self::ClipboardNotificationMs => "clipboard-notification-ms",
            Self::ClipboardNotificationName => "clipboard-notification-name",
            Self::Color => "color",
            Self::CompactMaxWidth => "compact-max-width",
            Self::DismissAction => "dismiss-action",
            Self::Display => "display",
            Self::DotColor => "dot-color",
            Self::DotRadius => "dot-radius",
            Self::DotSpacing => "dot-spacing",
            Self::DrawingColor => "drawing-color",
            Self::DrawingGridColor => "drawing-grid-color",
            Self::FillBorderDarken => "fill-border-darken",
            Self::FillHeight => "fill-height",
            Self::FillHeightWide => "fill-height-wide",
            Self::FillWidth => "fill-width",
            Self::FlexBasis => "flex-basis",
            Self::FlexDirection => "flex-direction",
            Self::FlexGrow => "flex-grow",
            Self::FlexShrink => "flex-shrink",
            Self::FlexWrap => "flex-wrap",
            Self::FlowDeclineColor => "flow-decline-color",
            Self::FlowGrowthColor => "flow-growth-color",
            Self::FlowMutedColor => "flow-muted-color",
            Self::FlowTextColor => "flow-text-color",
            Self::FocusOnDismiss => "focus-on-dismiss",
            Self::FocusOnHide => "focus-on-hide",
            Self::FontFamily => "font-family",
            Self::FontSize => "font-size",
            Self::FontSizeNarrow => "font-size-narrow",
            Self::FontVariantNumeric => "font-variant-numeric",
            Self::FontWeight => "font-weight",
            Self::Gap => "gap",
            Self::GridColumns => "grid-columns",
            Self::GridColumnsLarge => "grid-columns-large",
            Self::GridColumnsMedium => "grid-columns-medium",
            Self::GridColumnsWide => "grid-columns-wide",
            Self::GroupHoverBackground => "group-hover-background",
            Self::Height => "height",
            Self::HideBelowWide => "hide-below-wide",
            Self::HideDisabled => "hide-disabled",
            Self::HideWide => "hide-wide",
            Self::HoverBackground => "hover-background",
            Self::JustifyContent => "justify-content",
            Self::KeepButtonPalette => "keep-button-palette",
            Self::Layout => "layout",
            Self::LayoutBelowWide => "layout-below-wide",
            Self::LayoutNarrow => "layout-narrow",
            Self::Left => "left",
            Self::LetterSpacing => "letter-spacing",
            Self::LineHeight => "line-height",
            Self::Margin => "margin",
            Self::MarginBottom => "margin-bottom",
            Self::MarginHorizontal => "margin-horizontal",
            Self::MarginInlineStart => "margin-inline-start",
            Self::MarginLeft => "margin-left",
            Self::MarginRight => "margin-right",
            Self::MarginTop => "margin-top",
            Self::MarginVertical => "margin-vertical",
            Self::MaxHeight => "max-height",
            Self::MaxWidth => "max-width",
            Self::MenuCheckedSymbol => "menu-checked-symbol",
            Self::MinHeight => "min-height",
            Self::MinWidth => "min-width",
            Self::MinWidthWide => "min-width-wide",
            Self::ModalMargin => "modal-margin",
            Self::ModalOverlay => "modal-overlay",
            Self::ModalTopShare => "modal-top-share",
            Self::NavigationTitle => "navigation-title",
            Self::ObjectFit => "object-fit",
            Self::Opacity => "opacity",
            Self::Overflow => "overflow",
            Self::Padding => "padding",
            Self::PaddingBottom => "padding-bottom",
            Self::PaddingHorizontal => "padding-horizontal",
            Self::PaddingLeft => "padding-left",
            Self::PaddingNarrow => "padding-narrow",
            Self::PaddingRight => "padding-right",
            Self::PaddingTop => "padding-top",
            Self::PaddingVertical => "padding-vertical",
            Self::PlaceholderColor => "placeholder-color",
            Self::PlotDotRadius => "plot-dot-radius",
            Self::PlotGridAxis => "plot-grid-axis",
            Self::PlotGridAxisColor => "plot-grid-axis-color",
            Self::PlotGridBottom => "plot-grid-bottom",
            Self::PlotGridColor => "plot-grid-color",
            Self::PlotGridDashed => "plot-grid-dashed",
            Self::PlotGridDirection => "plot-grid-direction",
            Self::PlotGridIntervals => "plot-grid-intervals",
            Self::PlotGridTop => "plot-grid-top",
            Self::PlotInsetBottom => "plot-inset-bottom",
            Self::PlotInsetLeft => "plot-inset-left",
            Self::PlotInsetTop => "plot-inset-top",
            Self::PlotStrokeWidth => "plot-stroke-width",
            Self::Position => "position",
            Self::PressShadow => "press-shadow",
            Self::Preview => "preview",
            Self::RadioCheckedSymbol => "radio-checked-symbol",
            Self::RevealSelectedRow => "reveal-selected-row",
            Self::RibbonAlpha => "ribbon-alpha",
            Self::RibbonFadedAlpha => "ribbon-faded-alpha",
            Self::Right => "right",
            Self::ScrollAxisOnly => "scroll-axis-only",
            Self::ScrollDirection => "scroll-direction",
            Self::ScrollFade => "scroll-fade",
            Self::ScrollFadeColor => "scroll-fade-color",
            Self::ScrollSizing => "scroll-sizing",
            Self::SearchIcon => "search-icon",
            Self::SearchableField => "searchable-field",
            Self::SectionStyle => "section-style",
            Self::ShimmerColor => "shimmer-color",
            Self::ShimmerDirection => "shimmer-direction",
            Self::ShimmerSpread => "shimmer-spread",
            Self::StackBandLimit => "stack-band-limit",
            Self::TextAlign => "text-align",
            Self::TextOverflow => "text-overflow",
            Self::Top => "top",
            Self::TopRuleColor => "top-rule-color",
            Self::TopRuleWidth => "top-rule-width",
            Self::TransitionDuration => "transition-duration",
            Self::Underline => "underline",
            Self::Visibility => "visibility",
            Self::VisuallyHidden => "visually-hidden",
            Self::Width => "width",
            Self::WidthPercent => "width-percent",
            Self::WidthShare => "width-share",
            Self::WidthWide => "width-wide",
            Self::WindowAppearance => "window-appearance",
        }
    }
}

/// Property identifier for a compiled style entry.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PropKey {
    /// A known property mapped to a compact one-byte discriminant.
    Known(KnownProp),
    /// An application-specific property name outside [`KnownProp`].
    Custom(Cow<'static, str>),
}

impl PropKey {
    /// Convert a property name string into a known or custom key.
    #[must_use]
    pub fn from_name(name: &str) -> Self {
        match KnownProp::from_name(name) {
            Some(known) => Self::Known(known),
            None => Self::Custom(Cow::Owned(String::from(name))),
        }
    }

    /// Return the specificity tier used to sort properties within a class.
    #[must_use]
    pub const fn specificity(&self) -> u8 {
        match self {
            Self::Known(known) => known.specificity(),
            Self::Custom(_) => 0,
        }
    }

    /// Return the property name as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Known(known) => known.as_str(),
            Self::Custom(name) => name.as_ref(),
        }
    }
}

/// Layout and component keywords used by native style properties.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StyleKeyword {
    /// `start`
    Start,
    /// `center`
    Center,
    /// `end`
    End,
    /// `stretch`
    Stretch,
    /// `space-between`
    SpaceBetween,
    /// `space-around`
    SpaceAround,
    /// `horizontal`
    Horizontal,
    /// `vertical`
    Vertical,
    /// `row-reverse`
    RowReverse,
    /// `wrap`
    Wrap,
    /// `relative`
    Relative,
    /// `absolute`
    Absolute,
    /// `fixed`
    Fixed,
    /// `absolute-bottom`
    AbsoluteBottom,
    /// `absolute-bottom-end`
    AbsoluteBottomEnd,
    /// `absolute-end`
    AbsoluteEnd,
    /// `absolute-fill`
    AbsoluteFill,
    /// `absolute-start`
    AbsoluteStart,
    /// `absolute-top-start`
    AbsoluteTopStart,
    /// `toast`
    Toast,
    /// `flex`
    Flex,
    /// `grid`
    Grid,
    /// `block`
    Block,
    /// `inline`
    Inline,
    /// `none`
    None,
    /// `visible`
    Visible,
    /// `hidden`
    Hidden,
    /// `clip`
    Clip,
    /// `ellipsis`
    Ellipsis,
    /// `left`
    Left,
    /// `right`
    Right,
    /// `tabular-nums`
    TabularNums,
    /// `small`
    Small,
    /// `medium`
    Medium,
    /// `dialog`
    Dialog,
    /// `solid`
    Solid,
    /// `dashed`
    Dashed,
    /// `contain`
    Contain,
    /// `cover`
    Cover,
    /// `all`
    All,
    /// `top`
    Top,
    /// `across`
    Across,
    /// `diagonal`
    Diagonal,
    /// `down`
    Down,
    /// `field`
    Field,
    /// `icon`
    Icon,
    /// `content`
    Content,
    /// `plain`
    Plain,
    /// `underline`
    Underline,
    /// `reverse`
    Reverse,
    /// `opposite`
    Opposite,
    /// `system`
    System,
}

impl StyleKeyword {
    /// Parse a canonical keyword string.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "start" => Some(Self::Start),
            "center" => Some(Self::Center),
            "end" => Some(Self::End),
            "stretch" => Some(Self::Stretch),
            "space-between" => Some(Self::SpaceBetween),
            "space-around" => Some(Self::SpaceAround),
            "horizontal" => Some(Self::Horizontal),
            "vertical" => Some(Self::Vertical),
            "row-reverse" => Some(Self::RowReverse),
            "wrap" => Some(Self::Wrap),
            "relative" => Some(Self::Relative),
            "absolute" => Some(Self::Absolute),
            "fixed" => Some(Self::Fixed),
            "absolute-bottom" => Some(Self::AbsoluteBottom),
            "absolute-bottom-end" => Some(Self::AbsoluteBottomEnd),
            "absolute-end" => Some(Self::AbsoluteEnd),
            "absolute-fill" => Some(Self::AbsoluteFill),
            "absolute-start" => Some(Self::AbsoluteStart),
            "absolute-top-start" => Some(Self::AbsoluteTopStart),
            "toast" => Some(Self::Toast),
            "flex" => Some(Self::Flex),
            "grid" => Some(Self::Grid),
            "block" => Some(Self::Block),
            "inline" => Some(Self::Inline),
            "none" => Some(Self::None),
            "visible" => Some(Self::Visible),
            "hidden" => Some(Self::Hidden),
            "clip" => Some(Self::Clip),
            "ellipsis" => Some(Self::Ellipsis),
            "left" => Some(Self::Left),
            "right" => Some(Self::Right),
            "tabular-nums" => Some(Self::TabularNums),
            "small" => Some(Self::Small),
            "medium" => Some(Self::Medium),
            "dialog" => Some(Self::Dialog),
            "solid" => Some(Self::Solid),
            "dashed" => Some(Self::Dashed),
            "contain" => Some(Self::Contain),
            "cover" => Some(Self::Cover),
            "all" => Some(Self::All),
            "top" => Some(Self::Top),
            "across" => Some(Self::Across),
            "diagonal" => Some(Self::Diagonal),
            "down" => Some(Self::Down),
            "field" => Some(Self::Field),
            "icon" => Some(Self::Icon),
            "content" => Some(Self::Content),
            "plain" => Some(Self::Plain),
            "underline" => Some(Self::Underline),
            "reverse" => Some(Self::Reverse),
            "opposite" => Some(Self::Opposite),
            "system" => Some(Self::System),
            _ => None,
        }
    }

    /// Return the canonical string form of this keyword.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
            Self::Stretch => "stretch",
            Self::SpaceBetween => "space-between",
            Self::SpaceAround => "space-around",
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
            Self::RowReverse => "row-reverse",
            Self::Wrap => "wrap",
            Self::Relative => "relative",
            Self::Absolute => "absolute",
            Self::Fixed => "fixed",
            Self::AbsoluteBottom => "absolute-bottom",
            Self::AbsoluteBottomEnd => "absolute-bottom-end",
            Self::AbsoluteEnd => "absolute-end",
            Self::AbsoluteFill => "absolute-fill",
            Self::AbsoluteStart => "absolute-start",
            Self::AbsoluteTopStart => "absolute-top-start",
            Self::Toast => "toast",
            Self::Flex => "flex",
            Self::Grid => "grid",
            Self::Block => "block",
            Self::Inline => "inline",
            Self::None => "none",
            Self::Visible => "visible",
            Self::Hidden => "hidden",
            Self::Clip => "clip",
            Self::Ellipsis => "ellipsis",
            Self::Left => "left",
            Self::Right => "right",
            Self::TabularNums => "tabular-nums",
            Self::Small => "small",
            Self::Medium => "medium",
            Self::Dialog => "dialog",
            Self::Solid => "solid",
            Self::Dashed => "dashed",
            Self::Contain => "contain",
            Self::Cover => "cover",
            Self::All => "all",
            Self::Top => "top",
            Self::Across => "across",
            Self::Diagonal => "diagonal",
            Self::Down => "down",
            Self::Field => "field",
            Self::Icon => "icon",
            Self::Content => "content",
            Self::Plain => "plain",
            Self::Underline => "underline",
            Self::Reverse => "reverse",
            Self::Opposite => "opposite",
            Self::System => "system",
        }
    }
}

/// Postfix bytecode instruction for pre-parsed `calc`, `min`, `max`, and `clamp` expressions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CalcOp {
    /// Push a literal point or pixel value.
    PushPoints(f32),
    /// Push a percentage of `container_size`.
    PushPercent(f32),
    /// Push a multiple of `root_font_size`.
    PushRem(f32),
    /// Push a multiple of `parent_font_size`.
    PushEm(f32),
    /// Push a percentage of `viewport_width`.
    PushVw(f32),
    /// Push a percentage of `viewport_height`.
    PushVh(f32),
    /// Push a unitless number.
    PushNumber(f32),
    /// Pop two values and push their sum.
    Add,
    /// Pop `b` then `a` and push `a - b`.
    Sub,
    /// Pop two values and push their product.
    Mul,
    /// Pop `b` then `a` and push `a / b`.
    Div,
    /// Pop two values and push the smaller value.
    Min,
    /// Pop two values and push the larger value.
    Max,
    /// Pop `max`, `val`, and `min`, then push `max(min, min(val, max))`.
    Clamp,
}

/// Viewport and typography context used to resolve relative style values into points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeEvalContext {
    /// Whether dark appearance is active.
    pub dark: bool,
    /// Root font size in points used for `rem` units.
    pub root_font_size: f32,
    /// Parent font size in points used for `em` units.
    pub parent_font_size: f32,
    /// Viewport width in points used for `vw` units.
    pub viewport_width: f32,
    /// Viewport height in points used for `vh` units.
    pub viewport_height: f32,
    /// Containing axis size in points used for `%` units.
    pub container_size: f32,
}

impl Default for ThemeEvalContext {
    fn default() -> Self {
        Self {
            dark: false,
            root_font_size: 16.0,
            parent_font_size: 16.0,
            viewport_width: 0.0,
            viewport_height: 0.0,
            container_size: 0.0,
        }
    }
}

/// Typed value stored in a compiled native theme.
#[derive(Clone, Debug, PartialEq)]
pub enum StyleValue {
    /// Eight-bit RGBA color.
    Color(Rgba8),
    /// Logical points or pixels.
    Points(f32),
    /// Percentage value (`50.0` represents `50%`).
    Percent(f32),
    /// Root em length (`1.5` represents `1.5rem`).
    Rem(f32),
    /// Parent em length (`1.5` represents `1.5em`).
    Em(f32),
    /// Viewport width percentage (`50.0` represents `50vw`).
    Vw(f32),
    /// Viewport height percentage (`50.0` represents `50vh`).
    Vh(f32),
    /// Unitless floating-point number (such as opacity or flex grow).
    Number(f32),
    /// Non-negative integer (such as grid column count or duration in milliseconds).
    Int(u32),
    /// Boolean flag.
    Bool(bool),
    /// Known layout or component keyword.
    Keyword(StyleKeyword),
    /// Four edge lengths in top, right, bottom, left order.
    FourPoints([f32; 4]),
    /// Pre-parsed postfix calculation bytecode.
    Calc(Cow<'static, [CalcOp]>),
    /// Unparsed or free-form text value.
    Text(Cow<'static, str>),
}

impl StyleValue {
    /// Resolve this value into points using `ctx` with zero heap allocation.
    #[must_use]
    pub fn resolve_points(&self, ctx: &ThemeEvalContext) -> Option<f32> {
        match self {
            Self::Points(value) | Self::Number(value) => value.is_finite().then_some(*value),
            Self::Percent(pct) => {
                let resolved = (*pct / 100.0) * ctx.container_size;
                resolved.is_finite().then_some(resolved)
            }
            Self::Rem(rem) => {
                let resolved = *rem * ctx.root_font_size;
                resolved.is_finite().then_some(resolved)
            }
            Self::Em(em) => {
                let resolved = *em * ctx.parent_font_size;
                resolved.is_finite().then_some(resolved)
            }
            Self::Vw(vw) => {
                let resolved = (*vw / 100.0) * ctx.viewport_width;
                resolved.is_finite().then_some(resolved)
            }
            Self::Vh(vh) => {
                let resolved = (*vh / 100.0) * ctx.viewport_height;
                resolved.is_finite().then_some(resolved)
            }
            #[allow(clippy::cast_precision_loss)]
            Self::Int(value) => Some(*value as f32),
            Self::Calc(ops) => eval_calc(ops, ctx),
            Self::Color(_)
            | Self::Bool(_)
            | Self::Keyword(_)
            | Self::FourPoints(_)
            | Self::Text(_) => None,
        }
    }

    /// Return the color value when this variant is [`StyleValue::Color`].
    #[must_use]
    pub const fn as_color(&self) -> Option<Rgba8> {
        match self {
            Self::Color(color) => Some(*color),
            _ => None,
        }
    }

    /// Return the boolean value when this variant is [`StyleValue::Bool`].
    #[must_use]
    pub const fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(flag) => Some(*flag),
            _ => None,
        }
    }

    /// Return the keyword when this variant is [`StyleValue::Keyword`].
    #[must_use]
    pub const fn as_keyword(&self) -> Option<StyleKeyword> {
        match self {
            Self::Keyword(keyword) => Some(*keyword),
            _ => None,
        }
    }

    /// Return the text slice when this variant is [`StyleValue::Text`].
    #[must_use]
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text.as_ref()),
            _ => None,
        }
    }
}

/// Evaluate postfix [`CalcOp`] bytecode on a fixed 16-slot stack.
fn eval_calc(ops: &[CalcOp], ctx: &ThemeEvalContext) -> Option<f32> {
    let mut stack = [0.0_f32; 16];
    let mut sp: usize = 0;

    for &op in ops {
        match op {
            CalcOp::PushPoints(v) | CalcOp::PushNumber(v) => push_slot(&mut stack, &mut sp, v)?,
            CalcOp::PushPercent(p) => {
                push_slot(&mut stack, &mut sp, (p / 100.0) * ctx.container_size)?;
            }
            CalcOp::PushRem(r) => push_slot(&mut stack, &mut sp, r * ctx.root_font_size)?,
            CalcOp::PushEm(e) => push_slot(&mut stack, &mut sp, e * ctx.parent_font_size)?,
            CalcOp::PushVw(w) => {
                push_slot(&mut stack, &mut sp, (w / 100.0) * ctx.viewport_width)?;
            }
            CalcOp::PushVh(h) => {
                push_slot(&mut stack, &mut sp, (h / 100.0) * ctx.viewport_height)?;
            }
            CalcOp::Add => apply_binary(&mut stack, &mut sp, |a, b| Some(a + b))?,
            CalcOp::Sub => apply_binary(&mut stack, &mut sp, |a, b| Some(a - b))?,
            CalcOp::Mul => apply_binary(&mut stack, &mut sp, |a, b| Some(a * b))?,
            CalcOp::Div => apply_binary(&mut stack, &mut sp, |a, b| {
                (b != 0.0 && b.is_finite()).then_some(a / b)
            })?,
            CalcOp::Min => apply_binary(&mut stack, &mut sp, |a, b| Some(a.min(b)))?,
            CalcOp::Max => apply_binary(&mut stack, &mut sp, |a, b| Some(a.max(b)))?,
            CalcOp::Clamp => {
                if sp < 3 {
                    return None;
                }
                let max_v = stack[sp - 1];
                let val = stack[sp - 2];
                let min_v = stack[sp - 3];
                sp -= 2;
                // CSS clamp(MIN, VAL, MAX) equals max(MIN, min(VAL, MAX)).
                stack[sp - 1] = val.min(max_v).max(min_v);
            }
        }
    }

    (sp == 1 && stack[0].is_finite()).then_some(stack[0])
}

fn push_slot(stack: &mut [f32; 16], sp: &mut usize, value: f32) -> Option<()> {
    if *sp >= stack.len() {
        return None;
    }
    stack[*sp] = value;
    *sp += 1;
    Some(())
}

fn apply_binary(
    stack: &mut [f32; 16],
    sp: &mut usize,
    op: impl FnOnce(f32, f32) -> Option<f32>,
) -> Option<()> {
    if *sp < 2 {
        return None;
    }
    *sp -= 1;
    stack[*sp - 1] = op(stack[*sp - 1], stack[*sp])?;
    Some(())
}

/// Light and dark values for one compiled style property.
#[derive(Clone, Debug, PartialEq)]
pub struct StyleValuePair {
    /// Value for light appearance.
    pub light: StyleValue,
    /// Value for dark appearance.
    pub dark: StyleValue,
}

impl StyleValuePair {
    /// Create a pair with explicit light and dark values.
    #[must_use]
    pub const fn new(light: StyleValue, dark: StyleValue) -> Self {
        Self { light, dark }
    }

    /// Return the value for the active appearance mode.
    #[must_use]
    pub const fn get(&self, dark: bool) -> &StyleValue {
        if dark { &self.dark } else { &self.light }
    }
}

/// One compiled property entry inside a class style slice.
#[derive(Clone, Debug, PartialEq)]
pub struct CompiledProp {
    /// Property key.
    pub key: PropKey,
    /// Light and dark style values.
    pub values: StyleValuePair,
}

/// Compile-time perfect hash map from class name to sorted property slice.
pub type StaticNativeTheme = phf::Map<&'static str, &'static [CompiledProp]>;

/// Heap-allocated map from class name to sorted property slice.
pub type OwnedNativeTheme = BTreeMap<Box<str>, Box<[CompiledProp]>>;

/// Compiled native theme backed by either a static table or a runtime map.
#[derive(Clone, Debug)]
pub enum CompiledNativeTheme {
    /// Zero-allocation static table generated at build time.
    Static(&'static StaticNativeTheme),
    /// Shared runtime table parsed from a manifest or built from tokens.
    Owned(Arc<OwnedNativeTheme>),
}

impl PartialEq for CompiledNativeTheme {
    fn eq(&self, other: &Self) -> bool {
        if self.len() != other.len() {
            return false;
        }
        match self {
            Self::Static(map) => map
                .entries()
                .all(|(name, props)| other.class(name) == Some(*props)),
            Self::Owned(map) => map
                .iter()
                .all(|(name, props)| other.class(name) == Some(props.as_ref())),
        }
    }
}

impl CompiledNativeTheme {
    /// Create an empty compiled native theme.
    #[must_use]
    pub fn empty() -> Self {
        Self::Owned(Arc::new(BTreeMap::new()))
    }

    /// Return the number of classes in the theme.
    #[must_use]
    pub fn len(&self) -> usize {
        match self {
            Self::Static(map) => map.len(),
            Self::Owned(map) => map.len(),
        }
    }

    /// Return `true` when the theme contains no classes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Look up the pre-sorted property slice for a class name.
    #[must_use]
    pub fn class(&self, name: &str) -> Option<&[CompiledProp]> {
        match self {
            Self::Static(map) => map.get(name).copied(),
            Self::Owned(map) => map.get(name).map(Box::as_ref),
        }
    }

    /// Look up a single known property value for a class and appearance mode.
    #[must_use]
    pub fn prop(&self, class: &str, key: KnownProp, dark: bool) -> Option<&StyleValue> {
        let props = self.class(class)?;
        props.iter().find_map(|entry| {
            if entry.key == PropKey::Known(key) {
                Some(entry.values.get(dark))
            } else {
                None
            }
        })
    }

    /// Look up a property value by its string name for a class and appearance mode.
    #[must_use]
    pub fn prop_by_name(&self, class: &str, name: &str, dark: bool) -> Option<&StyleValue> {
        let props = self.class(class)?;
        props.iter().find_map(|entry| {
            if entry.key.as_str() == name {
                Some(entry.values.get(dark))
            } else {
                None
            }
        })
    }

    /// Resolve a known property value directly into points for `ctx`.
    #[must_use]
    pub fn resolve_points(
        &self,
        class: &str,
        key: KnownProp,
        ctx: &ThemeEvalContext,
    ) -> Option<f32> {
        self.prop(class, key, ctx.dark)?.resolve_points(ctx)
    }

    /// Materialize all classes and relative lengths for the given evaluation context.
    #[must_use]
    pub fn compute(&self, ctx: &ThemeEvalContext) -> ComputedNativeTheme {
        let mut classes = BTreeMap::new();
        match self {
            Self::Static(map) => {
                for (&name, &props) in map.entries() {
                    classes.insert(Box::from(name), compute_props(props, ctx));
                }
            }
            Self::Owned(map) => {
                for (name, props) in map.iter() {
                    classes.insert(name.clone(), compute_props(props, ctx));
                }
            }
        }
        ComputedNativeTheme {
            context: *ctx,
            classes,
        }
    }

    /// Parse a native theme manifest JSON string into a sorted [`CompiledNativeTheme`].
    ///
    /// # Errors
    /// Returns a JSON error when `json` is not a map of class names to property pairs.
    #[cfg(feature = "native-manifest")]
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        let values: NativeStyleValues = serde_json::from_str(json)?;
        Ok(Self::from_native_values(&values))
    }

    /// Compile a [`NativeStyleValues`] table into a sorted [`CompiledNativeTheme`].
    #[cfg(feature = "native-manifest")]
    #[must_use]
    pub fn from_native_values(values: &NativeStyleValues) -> Self {
        let mut classes = BTreeMap::new();
        for (class, props) in values {
            let mut compiled: Vec<CompiledProp> = props
                .iter()
                .map(|(name, pair)| compile_prop(name, &pair[0], &pair[1]))
                .collect();
            sort_compiled_props(&mut compiled);
            classes.insert(Box::from(class.as_str()), compiled.into_boxed_slice());
        }
        Self::Owned(Arc::new(classes))
    }

    /// Build a compiled theme from raw class-to-property entries.
    #[cfg(not(feature = "native-manifest"))]
    pub(crate) fn from_raw_map(raw: BTreeMap<String, BTreeMap<String, [String; 2]>>) -> Self {
        let mut classes = BTreeMap::new();
        for (class, props) in raw {
            let mut compiled: Vec<CompiledProp> = props
                .into_iter()
                .map(|(name, [light, dark])| compile_prop(&name, &light, &dark))
                .collect();
            sort_compiled_props(&mut compiled);
            classes.insert(class.into_boxed_str(), compiled.into_boxed_slice());
        }
        Self::Owned(Arc::new(classes))
    }

    /// Copy all entries from this compiled theme into a mutable map for merging.
    pub(crate) fn to_owned_map(&self) -> BTreeMap<Box<str>, Vec<CompiledProp>> {
        let mut out = BTreeMap::new();
        match self {
            Self::Static(map) => {
                for (&name, &props) in map.entries() {
                    out.insert(Box::from(name), props.to_vec());
                }
            }
            Self::Owned(map) => {
                for (name, props) in map.iter() {
                    out.insert(name.clone(), props.to_vec());
                }
            }
        }
        out
    }
}

/// One materialized property value for a fixed [`ThemeEvalContext`].
#[derive(Clone, Debug, PartialEq)]
pub struct ComputedProp {
    /// Property key.
    pub key: PropKey,
    /// Resolved value for the active appearance and evaluation context.
    pub value: StyleValue,
}

/// Materialized native theme with relative lengths resolved to points for one context.
#[derive(Clone, Debug, PartialEq)]
pub struct ComputedNativeTheme {
    context: ThemeEvalContext,
    classes: BTreeMap<Box<str>, Box<[ComputedProp]>>,
}

impl ComputedNativeTheme {
    /// Return the evaluation context used to materialize this theme.
    #[must_use]
    pub const fn context(&self) -> ThemeEvalContext {
        self.context
    }

    /// Return the number of classes in the materialized theme.
    #[must_use]
    pub fn len(&self) -> usize {
        self.classes.len()
    }

    /// Return `true` when the materialized theme contains no classes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.classes.is_empty()
    }

    /// Look up the materialized property slice for a class name.
    #[must_use]
    pub fn class(&self, name: &str) -> Option<&[ComputedProp]> {
        self.classes.get(name).map(Box::as_ref)
    }

    /// Look up a materialized property value for a class and known key.
    #[must_use]
    pub fn prop(&self, class: &str, key: KnownProp) -> Option<&StyleValue> {
        let props = self.class(class)?;
        props.iter().find_map(|entry| {
            if entry.key == PropKey::Known(key) {
                Some(&entry.value)
            } else {
                None
            }
        })
    }

    /// Look up a resolved point value for a class and known key.
    #[must_use]
    pub fn points(&self, class: &str, key: KnownProp) -> Option<f32> {
        match self.prop(class, key)? {
            StyleValue::Points(value) => Some(*value),
            other => other.resolve_points(&self.context),
        }
    }
}

fn compute_props(props: &[CompiledProp], ctx: &ThemeEvalContext) -> Box<[ComputedProp]> {
    props
        .iter()
        .map(|entry| {
            let selected = entry.values.get(ctx.dark);
            let value = match selected {
                StyleValue::Percent(_)
                | StyleValue::Rem(_)
                | StyleValue::Em(_)
                | StyleValue::Vw(_)
                | StyleValue::Vh(_)
                | StyleValue::Calc(_) => selected
                    .resolve_points(ctx)
                    .map_or_else(|| selected.clone(), StyleValue::Points),
                other => other.clone(),
            };
            ComputedProp {
                key: entry.key.clone(),
                value,
            }
        })
        .collect::<Vec<_>>()
        .into_boxed_slice()
}

/// Compile one raw property pair into a [`CompiledProp`].
#[must_use]
pub fn compile_prop(name: &str, light: &str, dark: &str) -> CompiledProp {
    let key = PropKey::from_name(name);
    let light_value = parse_style_value(&key, light);
    let dark_value = parse_style_value(&key, dark);
    CompiledProp {
        key,
        values: StyleValuePair::new(light_value, dark_value),
    }
}

/// Sort a class property slice once by `(specificity, key)`.
pub fn sort_compiled_props(props: &mut [CompiledProp]) {
    props.sort_by(|left, right| compare_prop_keys(&left.key, &right.key));
}

fn compare_prop_keys(left: &PropKey, right: &PropKey) -> Ordering {
    left.specificity()
        .cmp(&right.specificity())
        .then_with(|| left.cmp(right))
}

/// Parse a raw CSS or native manifest value into a typed [`StyleValue`].
#[must_use]
pub fn parse_style_value(prop: &PropKey, raw: &str) -> StyleValue {
    let trimmed = raw.trim();

    if is_text_only_prop(prop) {
        return StyleValue::Text(Cow::Owned(String::from(raw)));
    }

    if let Some(color) = Rgba8::parse_hex(trimmed) {
        return StyleValue::Color(color);
    }

    if trimmed == "true" {
        return StyleValue::Bool(true);
    }
    if trimmed == "false" {
        return StyleValue::Bool(false);
    }

    if is_calc_expression(trimmed) {
        if let Some(ops) = parse_calc_expression(trimmed) {
            return StyleValue::Calc(Cow::Owned(ops));
        }
        return StyleValue::Text(Cow::Owned(String::from(raw)));
    }

    if matches!(prop, PropKey::Known(KnownProp::WidthPercent)) {
        if let Some(pct) = trimmed
            .strip_suffix('%')
            .unwrap_or(trimmed)
            .parse::<f32>()
            .ok()
            .filter(|v| v.is_finite())
        {
            return StyleValue::Percent(pct);
        }
    }

    if is_int_prop(prop) {
        if let Ok(value) = trimmed.parse::<u32>() {
            return StyleValue::Int(value);
        }
    }

    if is_unitless_number_prop(prop) {
        if let Some(value) = trimmed.parse::<f32>().ok().filter(|v| v.is_finite()) {
            return StyleValue::Number(value);
        }
    }

    if let Some(four) = parse_four_points(trimmed) {
        return StyleValue::FourPoints(four);
    }

    if let Some(value) = parse_dimension_or_points(trimmed) {
        return value;
    }

    if let Some(keyword) = StyleKeyword::from_name(trimmed) {
        return StyleValue::Keyword(keyword);
    }

    StyleValue::Text(Cow::Owned(String::from(raw)))
}

fn is_text_only_prop(prop: &PropKey) -> bool {
    matches!(
        prop,
        PropKey::Known(
            KnownProp::ButtonIcon
                | KnownProp::ButtonSymbol
                | KnownProp::CheckboxIcon
                | KnownProp::CheckboxMixedIcon
                | KnownProp::ClipboardConfirmationIcon
                | KnownProp::ClipboardIconName
                | KnownProp::ClipboardNotificationName
                | KnownProp::DismissAction
                | KnownProp::FocusOnDismiss
                | KnownProp::FocusOnHide
                | KnownProp::FontFamily
                | KnownProp::MenuCheckedSymbol
                | KnownProp::RadioCheckedSymbol
        )
    )
}

fn is_int_prop(prop: &PropKey) -> bool {
    matches!(
        prop,
        PropKey::Known(
            KnownProp::ClipboardConfirmationMs
                | KnownProp::ClipboardNotificationMs
                | KnownProp::GridColumns
                | KnownProp::GridColumnsLarge
                | KnownProp::GridColumnsMedium
                | KnownProp::GridColumnsWide
                | KnownProp::PlotGridAxis
                | KnownProp::PlotGridBottom
                | KnownProp::PlotGridIntervals
                | KnownProp::PlotGridTop
                | KnownProp::RibbonAlpha
                | KnownProp::RibbonFadedAlpha
                | KnownProp::StackBandLimit
        )
    )
}

fn is_unitless_number_prop(prop: &PropKey) -> bool {
    matches!(
        prop,
        PropKey::Known(
            KnownProp::FillBorderDarken
                | KnownProp::FlexGrow
                | KnownProp::FlexShrink
                | KnownProp::FontWeight
                | KnownProp::ModalTopShare
                | KnownProp::Opacity
                | KnownProp::ShimmerSpread
                | KnownProp::WidthShare
        )
    )
}

fn parse_four_points(raw: &str) -> Option<[f32; 4]> {
    let mut parts = raw.split_ascii_whitespace();
    let a = parse_point_token(parts.next()?)?;
    let b = parse_point_token(parts.next()?)?;
    let c = parse_point_token(parts.next()?)?;
    let d = parse_point_token(parts.next()?)?;
    if parts.next().is_some() {
        return None;
    }
    Some([a, b, c, d])
}

fn parse_point_token(token: &str) -> Option<f32> {
    let stripped = token
        .strip_suffix("px")
        .or_else(|| token.strip_suffix("pt"))
        .unwrap_or(token);
    stripped.parse::<f32>().ok().filter(|v| v.is_finite())
}

fn parse_dimension_or_points(raw: &str) -> Option<StyleValue> {
    if let Some(num) = raw.strip_suffix('%') {
        let value = num.parse::<f32>().ok().filter(|v| v.is_finite())?;
        return Some(StyleValue::Percent(value));
    }
    if let Some(num) = raw.strip_suffix("rem") {
        let value = num.parse::<f32>().ok().filter(|v| v.is_finite())?;
        return Some(StyleValue::Rem(value));
    }
    if let Some(num) = raw.strip_suffix("em") {
        let value = num.parse::<f32>().ok().filter(|v| v.is_finite())?;
        return Some(StyleValue::Em(value));
    }
    if let Some(num) = raw.strip_suffix("vw") {
        let value = num.parse::<f32>().ok().filter(|v| v.is_finite())?;
        return Some(StyleValue::Vw(value));
    }
    if let Some(num) = raw.strip_suffix("vh") {
        let value = num.parse::<f32>().ok().filter(|v| v.is_finite())?;
        return Some(StyleValue::Vh(value));
    }
    if let Some(num) = raw.strip_suffix("px").or_else(|| raw.strip_suffix("pt")) {
        let value = num.parse::<f32>().ok().filter(|v| v.is_finite())?;
        return Some(StyleValue::Points(value));
    }
    if let Some(value) = raw.parse::<f32>().ok().filter(|v| v.is_finite()) {
        return Some(StyleValue::Points(value));
    }
    None
}

fn is_calc_expression(raw: &str) -> bool {
    raw.starts_with("calc(")
        || raw.starts_with("min(")
        || raw.starts_with("max(")
        || raw.starts_with("clamp(")
}

/// Recursive-descent parser for CSS `calc`, `min`, `max`, and `clamp` expressions.
struct CalcParser<'a> {
    input: &'a [u8],
    pos: usize,
    ops: Vec<CalcOp>,
}

fn parse_calc_expression(raw: &str) -> Option<Vec<CalcOp>> {
    let mut parser = CalcParser {
        input: raw.as_bytes(),
        pos: 0,
        ops: Vec::new(),
    };
    parser.parse_primary()?;
    parser.skip_ws();
    if parser.pos != parser.input.len() || parser.ops.is_empty() {
        return None;
    }
    Some(parser.ops)
}

impl CalcParser<'_> {
    fn skip_ws(&mut self) {
        while self.pos < self.input.len() && self.input[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.input.get(self.pos).copied()
    }

    fn parse_add(&mut self) -> Option<()> {
        self.parse_mul()?;
        loop {
            self.skip_ws();
            match self.peek() {
                Some(b'+') => {
                    self.pos += 1;
                    self.parse_mul()?;
                    self.ops.push(CalcOp::Add);
                }
                Some(b'-') => {
                    self.pos += 1;
                    self.parse_mul()?;
                    self.ops.push(CalcOp::Sub);
                }
                _ => break,
            }
        }
        Some(())
    }

    fn parse_mul(&mut self) -> Option<()> {
        self.parse_unary()?;
        loop {
            self.skip_ws();
            match self.peek() {
                Some(b'*') => {
                    self.pos += 1;
                    self.parse_unary()?;
                    self.ops.push(CalcOp::Mul);
                }
                Some(b'/') => {
                    self.pos += 1;
                    self.parse_unary()?;
                    self.ops.push(CalcOp::Div);
                }
                _ => break,
            }
        }
        Some(())
    }

    fn parse_unary(&mut self) -> Option<()> {
        self.skip_ws();
        match self.peek() {
            Some(b'+') => {
                self.pos += 1;
                self.parse_unary()
            }
            Some(b'-') => {
                self.pos += 1;
                self.ops.push(CalcOp::PushNumber(0.0));
                self.parse_unary()?;
                self.ops.push(CalcOp::Sub);
                Some(())
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Option<()> {
        self.skip_ws();
        match self.peek()? {
            b'(' => {
                self.pos += 1;
                self.parse_add()?;
                self.skip_ws();
                if self.peek() != Some(b')') {
                    return None;
                }
                self.pos += 1;
                Some(())
            }
            b'a'..=b'z' | b'A'..=b'Z' => self.parse_function(),
            b'0'..=b'9' | b'.' => self.parse_number_with_unit(),
            _ => None,
        }
    }

    fn parse_function(&mut self) -> Option<()> {
        let start = self.pos;
        while self.pos < self.input.len() && self.input[self.pos].is_ascii_alphabetic() {
            self.pos += 1;
        }
        let name = core::str::from_utf8(&self.input[start..self.pos]).ok()?;
        if self.peek() != Some(b'(') {
            return None;
        }
        self.pos += 1;

        match name {
            "calc" => {
                self.parse_add()?;
                self.skip_ws();
                if self.peek() != Some(b')') {
                    return None;
                }
                self.pos += 1;
                Some(())
            }
            "min" | "max" => {
                let op = if name == "min" {
                    CalcOp::Min
                } else {
                    CalcOp::Max
                };
                self.parse_add()?;
                let mut count = 1usize;
                loop {
                    self.skip_ws();
                    match self.peek() {
                        Some(b',') => {
                            self.pos += 1;
                            self.parse_add()?;
                            self.ops.push(op);
                            count += 1;
                        }
                        Some(b')') => {
                            self.pos += 1;
                            break;
                        }
                        _ => return None,
                    }
                }
                (count >= 2).then_some(())
            }
            "clamp" => {
                self.parse_add()?;
                self.skip_ws();
                if self.peek() != Some(b',') {
                    return None;
                }
                self.pos += 1;
                self.parse_add()?;
                self.skip_ws();
                if self.peek() != Some(b',') {
                    return None;
                }
                self.pos += 1;
                self.parse_add()?;
                self.skip_ws();
                if self.peek() != Some(b')') {
                    return None;
                }
                self.pos += 1;
                self.ops.push(CalcOp::Clamp);
                Some(())
            }
            _ => None,
        }
    }

    fn parse_number_with_unit(&mut self) -> Option<()> {
        let start = self.pos;
        let mut saw_dot = false;
        while self.pos < self.input.len() {
            match self.input[self.pos] {
                b'0'..=b'9' => self.pos += 1,
                b'.' if !saw_dot => {
                    saw_dot = true;
                    self.pos += 1;
                }
                _ => break,
            }
        }
        let num_str = core::str::from_utf8(&self.input[start..self.pos]).ok()?;
        let value = num_str.parse::<f32>().ok().filter(|v| v.is_finite())?;

        let unit_start = self.pos;
        if self.peek() == Some(b'%') {
            self.pos += 1;
            self.ops.push(CalcOp::PushPercent(value));
            return Some(());
        }
        while self.pos < self.input.len() && self.input[self.pos].is_ascii_alphabetic() {
            self.pos += 1;
        }
        let unit = core::str::from_utf8(&self.input[unit_start..self.pos]).ok()?;
        let op = match unit {
            "" => CalcOp::PushNumber(value),
            "px" | "pt" => CalcOp::PushPoints(value),
            "rem" => CalcOp::PushRem(value),
            "em" => CalcOp::PushEm(value),
            "vw" => CalcOp::PushVw(value),
            "vh" => CalcOp::PushVh(value),
            _ => return None,
        };
        self.ops.push(op);
        Some(())
    }
}
