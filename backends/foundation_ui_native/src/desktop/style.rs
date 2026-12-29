//! Map portable layout and compiled theme values to GPUI styles.

use super::{DesktopDirection, DesktopNode};
use foundation_theme::compiled::{
    CompiledNativeTheme, KnownProp, PropKey, StyleKeyword, StyleValue, ThemeEvalContext,
};
use foundation_ui_wire::{Alignment, FontPlatform, LengthT, LengthUnit, first_platform_family};
use gpui::{
    DefiniteLength, FontFeatureTag, FontFeatures, FontWeight, Length, Pixels, Rgba, Styled,
    Toggled, px, relative,
};

const MEDIUM_WIDTH: f32 = 704.0;
const WIDE_WIDTH: f32 = 1120.0;
const LARGE_WIDTH: f32 = 1568.0;

/// Viewport dimensions and appearance mode for style resolution.
#[derive(Clone, Copy)]
pub struct Viewport {
    pub(super) width: f32,
    pub(super) height: f32,
    pub(super) dark: bool,
}

impl Viewport {
    /// Create a viewport with width, height, and dark appearance flag.
    #[must_use]
    pub const fn new(width: f32, height: f32, dark: bool) -> Self {
        Self {
            width,
            height,
            dark,
        }
    }

    pub(super) const fn eval_context(self) -> ThemeEvalContext {
        ThemeEvalContext {
            dark: self.dark,
            root_font_size: 16.0,
            parent_font_size: 16.0,
            viewport_width: self.width,
            viewport_height: self.height,
            container_size: 0.0,
        }
    }
}

const fn default_eval_context(dark: bool) -> ThemeEvalContext {
    ThemeEvalContext {
        dark,
        root_font_size: 16.0,
        parent_font_size: 16.0,
        viewport_width: 0.0,
        viewport_height: 0.0,
        container_size: 0.0,
    }
}

pub(super) fn is_narrow(width: f32) -> bool {
    width < MEDIUM_WIDTH
}

/// Look up the last matching compiled value for a known property on `node`.
pub(super) fn prop<'a>(
    node: &DesktopNode,
    theme: &'a CompiledNativeTheme,
    key: KnownProp,
    dark: bool,
) -> Option<&'a StyleValue> {
    node.classes()
        .split_whitespace()
        .rev()
        .find_map(|class| theme.prop(class, key, dark))
}

/// Look up the last matching compiled value for a custom property name on `node`.
pub(super) fn custom_prop<'a>(
    node: &DesktopNode,
    theme: &'a CompiledNativeTheme,
    name: &str,
    dark: bool,
) -> Option<&'a StyleValue> {
    node.classes()
        .split_whitespace()
        .rev()
        .find_map(|class| theme.prop_by_name(class, name, dark))
}

/// Convert a compiled style value to a GPUI RGBA color.
pub(super) fn as_color(value: &StyleValue) -> Option<Rgba> {
    match value {
        StyleValue::Color(rgba8) => Some(gpui::rgba(rgba8.to_u32())),
        StyleValue::Text(raw) => Rgba::try_from(raw.as_ref()).ok(),
        _ => None,
    }
}

/// Format a compiled color value as a lowercase hexadecimal string.
#[cfg(feature = "desktop-headless-tests")]
pub(super) fn format_color(value: &StyleValue) -> Option<String> {
    match value {
        StyleValue::Color(rgba8) if rgba8.a == 255 => {
            Some(format!("#{:02x}{:02x}{:02x}", rgba8.r, rgba8.g, rgba8.b))
        }
        StyleValue::Color(rgba8) => Some(format!(
            "#{:02x}{:02x}{:02x}{:02x}",
            rgba8.r, rgba8.g, rgba8.b, rgba8.a
        )),
        StyleValue::Text(raw) => Some(raw.as_ref().to_owned()),
        _ => None,
    }
}

/// Look up a typed color property on `node`.
#[must_use]
pub fn color(
    node: &DesktopNode,
    theme: &CompiledNativeTheme,
    key: KnownProp,
    dark: bool,
) -> Option<Rgba> {
    prop(node, theme, key, dark).and_then(as_color)
}

/// Look up a non-negative point length property on `node`.
#[must_use]
pub fn points(
    node: &DesktopNode,
    theme: &CompiledNativeTheme,
    key: KnownProp,
    dark: bool,
) -> Option<Pixels> {
    let ctx = default_eval_context(dark);
    prop(node, theme, key, dark).and_then(|value| value_to_points(value, &ctx))
}

/// Look up a non-negative point length property using viewport evaluation context.
pub(super) fn resolve_points(
    node: &DesktopNode,
    theme: &CompiledNativeTheme,
    key: KnownProp,
    viewport: Viewport,
) -> Option<Pixels> {
    let ctx = viewport.eval_context();
    prop(node, theme, key, viewport.dark).and_then(|value| value_to_points(value, &ctx))
}

/// Look up a signed point length property on `node`.
pub(super) fn signed_points(
    node: &DesktopNode,
    theme: &CompiledNativeTheme,
    key: KnownProp,
    dark: bool,
) -> Option<Pixels> {
    let ctx = default_eval_context(dark);
    prop(node, theme, key, dark).and_then(|value| value_to_signed_points(value, &ctx))
}

/// Look up a finite floating-point number property on `node`.
pub(super) fn number(
    node: &DesktopNode,
    theme: &CompiledNativeTheme,
    key: KnownProp,
    dark: bool,
) -> Option<f32> {
    prop(node, theme, key, dark).and_then(as_number)
}

/// Look up a non-negative integer property on `node`.
pub(super) fn int(
    node: &DesktopNode,
    theme: &CompiledNativeTheme,
    key: KnownProp,
    dark: bool,
) -> Option<u32> {
    prop(node, theme, key, dark).and_then(as_u32)
}

/// Return whether a boolean property on `node` evaluates to `true`.
pub(super) fn flag(
    node: &DesktopNode,
    theme: &CompiledNativeTheme,
    key: KnownProp,
    dark: bool,
) -> bool {
    matches!(prop(node, theme, key, dark), Some(StyleValue::Bool(true)))
}

/// Look up a keyword property on `node`.
pub(super) fn keyword(
    node: &DesktopNode,
    theme: &CompiledNativeTheme,
    key: KnownProp,
    dark: bool,
) -> Option<StyleKeyword> {
    prop(node, theme, key, dark).and_then(StyleValue::as_keyword)
}

/// Look up a text property on `node`.
pub(super) fn text<'a>(
    node: &DesktopNode,
    theme: &'a CompiledNativeTheme,
    key: KnownProp,
    dark: bool,
) -> Option<&'a str> {
    prop(node, theme, key, dark).and_then(StyleValue::as_text)
}

/// Look up a non-negative point length from a custom property name on `node`.
pub(super) fn custom_points(
    node: &DesktopNode,
    theme: &CompiledNativeTheme,
    name: &str,
    dark: bool,
) -> Option<Pixels> {
    let ctx = default_eval_context(dark);
    custom_prop(node, theme, name, dark).and_then(|value| value_to_points(value, &ctx))
}

/// Look up a finite floating-point number from a custom property name on `node`.
pub(super) fn custom_number(
    node: &DesktopNode,
    theme: &CompiledNativeTheme,
    name: &str,
    dark: bool,
) -> Option<f32> {
    custom_prop(node, theme, name, dark).and_then(as_number)
}

/// Look up a non-negative integer from a custom property name on `node`.
pub(super) fn custom_int(
    node: &DesktopNode,
    theme: &CompiledNativeTheme,
    name: &str,
    dark: bool,
) -> Option<u64> {
    custom_prop(node, theme, name, dark).and_then(|value| as_u32(value).map(u64::from))
}

fn as_number(value: &StyleValue) -> Option<f32> {
    match value {
        StyleValue::Number(v) | StyleValue::Points(v) if v.is_finite() => Some(*v),
        #[expect(
            clippy::cast_precision_loss,
            reason = "Theme numeric values fit within f32 precision"
        )]
        StyleValue::Int(v) => Some(*v as f32),
        _ => None,
    }
}

fn as_u32(value: &StyleValue) -> Option<u32> {
    match value {
        StyleValue::Int(v) => Some(*v),
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "Non-negative whole numbers fit within u32"
        )]
        StyleValue::Number(v) | StyleValue::Points(v)
            if v.is_finite() && *v >= 0.0 && v.fract() == 0.0 =>
        {
            Some(*v as u32)
        }
        _ => None,
    }
}

fn value_to_signed_points(value: &StyleValue, ctx: &ThemeEvalContext) -> Option<Pixels> {
    match value {
        StyleValue::Points(v) | StyleValue::Number(v) if v.is_finite() => Some(px(*v)),
        #[expect(
            clippy::cast_precision_loss,
            reason = "Theme integer pixel sizes fit within f32 precision"
        )]
        StyleValue::Int(v) => Some(px(*v as f32)),
        StyleValue::Rem(_)
        | StyleValue::Em(_)
        | StyleValue::Vw(_)
        | StyleValue::Vh(_)
        | StyleValue::Calc(_) => value.resolve_points(ctx).map(px),
        _ => None,
    }
}

fn value_to_points(value: &StyleValue, ctx: &ThemeEvalContext) -> Option<Pixels> {
    value_to_signed_points(value, ctx).filter(|value| *value >= px(0.0))
}

fn as_length(value: &StyleValue, ctx: &ThemeEvalContext) -> Option<Length> {
    match value {
        StyleValue::Points(v) if v.is_finite() => Some(px(*v).into()),
        StyleValue::Percent(p) if p.is_finite() => Some(relative(*p / 100.0).into()),
        StyleValue::Rem(r) if r.is_finite() => Some(gpui::rems(*r).into()),
        StyleValue::Em(_) | StyleValue::Vw(_) | StyleValue::Vh(_) | StyleValue::Calc(_) => {
            value.resolve_points(ctx).map(|v| px(v).into())
        }
        StyleValue::Text(raw) => Length::try_from(raw.as_ref()).ok(),
        _ => None,
    }
}

/// A node can collapse at its own maximum compact width. Grids keep their column thresholds.
fn uses_wide_layout(node: &DesktopNode, theme: &CompiledNativeTheme, viewport: Viewport) -> bool {
    resolve_points(node, theme, KnownProp::CompactMaxWidth, viewport)
        .map_or(viewport.width >= WIDE_WIDTH, |limit| {
            px(viewport.width) > limit
        })
}

pub(super) fn hidden_in_viewport(
    node: &DesktopNode,
    theme: &CompiledNativeTheme,
    viewport: Viewport,
) -> bool {
    let property = if uses_wide_layout(node, theme, viewport) {
        KnownProp::HideWide
    } else {
        KnownProp::HideBelowWide
    };
    flag(node, theme, property, viewport.dark)
}

/// Position layers and apply the leading margin after the host resolves the inherited reading direction.
pub(super) fn place_inline<E: Styled>(
    element: E,
    node: &DesktopNode,
    theme: &CompiledNativeTheme,
    dark: bool,
    direction: DesktopDirection,
) -> E {
    let rtl = direction == DesktopDirection::RightToLeft;
    let element = match keyword(node, theme, KnownProp::AlignSelf, dark) {
        Some(StyleKeyword::Start) if rtl => element.self_end(),
        Some(StyleKeyword::End) if !rtl => element.self_end(),
        Some(StyleKeyword::Start | StyleKeyword::End) => element.self_start(),
        Some(StyleKeyword::Center) => element.self_center(),
        _ => element,
    };
    let inset = |key| signed_points(node, theme, key, dark).unwrap_or_default();
    let element = match keyword(node, theme, KnownProp::Position, dark) {
        Some(StyleKeyword::AbsoluteBottomEnd) => {
            let layer = element.absolute().bottom(inset(KnownProp::Bottom));
            if rtl {
                layer.left(inset(KnownProp::Right))
            } else {
                layer.right(inset(KnownProp::Right))
            }
        }
        Some(StyleKeyword::AbsoluteTopStart) => {
            let layer = element.absolute().top(inset(KnownProp::Top));
            if rtl {
                layer.right(inset(KnownProp::Left))
            } else {
                layer.left(inset(KnownProp::Left))
            }
        }
        Some(StyleKeyword::AbsoluteFill) => element.absolute().top_0().left_0().size_full(),
        Some(StyleKeyword::AbsoluteEnd) => {
            let top = inset(KnownProp::Top);
            let right = inset(KnownProp::Right);
            let layer = element.absolute().top(top);
            match direction {
                DesktopDirection::LeftToRight => layer.right(right),
                DesktopDirection::RightToLeft => layer.left(right),
            }
        }
        Some(StyleKeyword::AbsoluteBottom) => element.absolute().bottom_0().left_0(),
        Some(StyleKeyword::AbsoluteStart) => {
            let layer = element.absolute().top_0().h_full();
            match direction {
                DesktopDirection::LeftToRight => layer.left_0(),
                DesktopDirection::RightToLeft => layer.right_0(),
            }
        }
        _ => element,
    };
    let Some(margin) = signed_points(node, theme, KnownProp::MarginInlineStart, dark) else {
        return element;
    };
    match direction {
        DesktopDirection::LeftToRight => element.ml(margin),
        DesktopDirection::RightToLeft => element.mr(margin),
    }
}

pub(super) fn layout<E: Styled>(
    mut element: E,
    node: &DesktopNode,
    theme: &CompiledNativeTheme,
    viewport: Viewport,
    direction: DesktopDirection,
) -> E {
    let columns = [
        (LARGE_WIDTH, KnownProp::GridColumnsLarge),
        (WIDE_WIDTH, KnownProp::GridColumnsWide),
        (MEDIUM_WIDTH, KnownProp::GridColumnsMedium),
        (0.0, KnownProp::GridColumns),
    ]
    .into_iter()
    .filter(|(width, _)| viewport.width >= *width)
    .find_map(|(_, key)| int(node, theme, key, viewport.dark).and_then(|n| u16::try_from(n).ok()))
    .filter(|count| *count > 0);
    if let Some(columns) = columns {
        return element.grid().grid_cols(columns).items_stretch();
    }
    if keyword(node, theme, KnownProp::FlexDirection, viewport.dark)
        == Some(StyleKeyword::RowReverse)
    {
        return match direction {
            DesktopDirection::LeftToRight => element.flex_row_reverse(),
            DesktopDirection::RightToLeft => element.flex_row(),
        };
    }
    let axis = if viewport.width < MEDIUM_WIDTH {
        keyword(node, theme, KnownProp::LayoutNarrow, viewport.dark)
    } else {
        None
    }
    .or_else(|| {
        (!uses_wide_layout(node, theme, viewport))
            .then(|| keyword(node, theme, KnownProp::LayoutBelowWide, viewport.dark))
            .flatten()
    })
    .or_else(|| keyword(node, theme, KnownProp::Layout, viewport.dark));
    element = match axis {
        Some(StyleKeyword::Horizontal) => element.flex_row(),
        Some(StyleKeyword::Vertical) => element.flex_col(),
        _ => element,
    };
    element
}

pub(super) fn underline_tab<E: Styled + gpui::StatefulInteractiveElement>(
    element: E,
    node: &DesktopNode,
    theme: &CompiledNativeTheme,
    dark: bool,
    selected: bool,
) -> E {
    let accent =
        color(node, theme, KnownProp::AccentColor, dark).unwrap_or_else(|| gpui::rgb(0x0024_57C5));
    let element = element.border_b(px(3.0)).aria_toggled(if selected {
        Toggled::True
    } else {
        Toggled::False
    });
    if selected {
        element
            .border_color(accent)
            .text_color(accent)
            .font_weight(FontWeight(750.0))
    } else {
        element.border_color(gpui::transparent_black())
    }
}

fn apply_dimensions<E: Styled>(mut element: E, node: &DesktopNode) -> E {
    if let Some(width) = node.width() {
        element = element.w(length(width));
    }
    if let Some(height) = node.height() {
        element = element.h(length(height));
    }
    element = match node.alignment() {
        Some(Alignment::Start) => element.items_start(),
        Some(Alignment::Center) => element.items_center(),
        Some(Alignment::End) => element.items_end(),
        Some(Alignment::Stretch) => element.items_stretch(),
        _ => element,
    };
    if let Some(spacing) = node.spacing() {
        element = element.gap(inset(spacing));
    }
    if let Some(padding) = node.padding() {
        element = element.p(inset(padding));
    }
    element
}

// A field can hold any red, green, blue and alpha value.
// A theme swatch also supplies its color for dark windows.
fn selected_fill(node: &DesktopNode, dark: bool) -> Option<Rgba> {
    node.classes().split_ascii_whitespace().find_map(|class| {
        let pair = class.strip_prefix("color-fill-")?;
        let digits = pair
            .split_once('-')
            .map_or(pair, |(light, night)| if dark { night } else { light });
        if digits.len() != 8 {
            return None;
        }
        u32::from_str_radix(digits, 16).ok().map(gpui::rgba)
    })
}

/// Apply portable dimensions and compiled theme properties to a GPUI element.
#[must_use]
pub fn apply<E: Styled>(
    element: E,
    node: &DesktopNode,
    theme: &CompiledNativeTheme,
    viewport: Viewport,
) -> E {
    let mut element = apply_dimensions(element, node);
    let eval_ctx = viewport.eval_context();

    for class in node.classes().split_whitespace() {
        if class == "tabular-nums" {
            element = element.font_features(tabular_nums_features());
        }
        let Some(properties) = theme.class(class) else {
            continue;
        };
        for entry in properties {
            let PropKey::Known(property) = entry.key else {
                continue;
            };
            element = apply_prop(
                element,
                node,
                theme,
                viewport,
                &eval_ctx,
                property,
                entry.values.get(viewport.dark),
            );
        }
    }

    apply_fill(element, node, theme, viewport.dark)
}

#[expect(
    clippy::too_many_lines,
    reason = "Property dispatch maps each known theme property to its GPUI builder call"
)]
fn apply_prop<E: Styled>(
    element: E,
    node: &DesktopNode,
    theme: &CompiledNativeTheme,
    viewport: Viewport,
    eval_ctx: &ThemeEvalContext,
    property: KnownProp,
    value: &StyleValue,
) -> E {
    match property {
        KnownProp::Background
        | KnownProp::Color
        | KnownProp::BorderColor
        | KnownProp::TopRuleColor => {
            if let Some(color) = as_color(value) {
                match property {
                    KnownProp::Background => element.bg(color),
                    KnownProp::Color => element.text_color(color),
                    _ => element.border_color(color),
                }
            } else {
                element
            }
        }
        KnownProp::HideDisabled
            if matches!(value, StyleValue::Bool(true)) && !node.is_enabled() =>
        {
            element.hidden()
        }
        KnownProp::VisuallyHidden if matches!(value, StyleValue::Bool(true)) => {
            element.absolute().opacity(0.0).w(px(1.0)).h(px(1.0))
        }
        KnownProp::Opacity => match as_number(value) {
            Some(alpha) if (0.0..=1.0).contains(&alpha) => element.opacity(alpha),
            _ => element,
        },
        KnownProp::BoxShadow => match value {
            StyleValue::Keyword(StyleKeyword::Small) => element.shadow_sm(),
            StyleValue::Keyword(StyleKeyword::Dialog) => element.shadow(dialog_shadow()),
            _ => element,
        },
        KnownProp::FillWidth if matches!(value, StyleValue::Bool(true)) => element.w_full(),
        KnownProp::FlexShrink => match as_number(value) {
            Some(shrink) if shrink >= 0.0 => element.flex_shrink(shrink),
            _ => element,
        },
        KnownProp::BorderStyle if matches!(value, StyleValue::Keyword(StyleKeyword::Dashed)) => {
            element.border_dashed()
        }
        KnownProp::Overflow if matches!(value, StyleValue::Keyword(StyleKeyword::Hidden)) => {
            element.overflow_hidden()
        }
        KnownProp::WidthPercent => match value {
            StyleValue::Percent(percent)
            | StyleValue::Number(percent)
            | StyleValue::Points(percent)
                if (0.0..=100.0).contains(percent) =>
            {
                element.w(relative(*percent / 100.0))
            }
            _ => element,
        },
        KnownProp::FlexWrap if matches!(value, StyleValue::Keyword(StyleKeyword::Wrap)) => {
            element.flex_wrap()
        }
        KnownProp::FillHeight if matches!(value, StyleValue::Bool(true)) => element.h_full(),
        KnownProp::FillHeightWide
            if matches!(value, StyleValue::Bool(true))
                && uses_wide_layout(node, theme, viewport) =>
        {
            element.h_full()
        }
        KnownProp::TextOverflow if matches!(value, StyleValue::Keyword(StyleKeyword::Ellipsis)) => {
            element.truncate()
        }
        KnownProp::TextAlign => match value {
            StyleValue::Keyword(StyleKeyword::Center) => element.text_center(),
            StyleValue::Keyword(StyleKeyword::Right) => element.text_right(),
            _ => element,
        },
        KnownProp::WidthShare if viewport.width >= MEDIUM_WIDTH => match as_number(value) {
            Some(share) if share > 0.0 => element.flex_basis(px(0.0)).flex_grow(share),
            _ => element,
        },
        KnownProp::FlexGrow => match as_number(value) {
            Some(grow) if grow >= 0.0 => element.flex_grow(grow),
            _ => element,
        },
        KnownProp::FontFamily => {
            if let Some(raw) = value.as_text() {
                let family = first_platform_family(raw, FontPlatform::current())
                    .map_or_else(|| raw.to_owned(), std::borrow::Cow::into_owned);
                element.font_family(family)
            } else {
                element
            }
        }
        KnownProp::FontWeight => match as_number(value) {
            Some(weight) => element.font_weight(FontWeight(weight)),
            None => element,
        },
        KnownProp::FontVariantNumeric
            if matches!(value, StyleValue::Keyword(StyleKeyword::TabularNums)) =>
        {
            element.font_features(tabular_nums_features())
        }
        KnownProp::JustifyContent => match value {
            StyleValue::Keyword(StyleKeyword::Start) => element.justify_start(),
            StyleValue::Keyword(StyleKeyword::Center) => element.justify_center(),
            StyleValue::Keyword(StyleKeyword::End) => element.justify_end(),
            StyleValue::Keyword(StyleKeyword::SpaceBetween) => element.justify_between(),
            _ => element,
        },
        KnownProp::AlignItems if matches!(value, StyleValue::Keyword(StyleKeyword::Center)) => {
            element.items_center()
        }
        KnownProp::MaxWidth | KnownProp::MaxHeight => match as_length(value, eval_ctx) {
            Some(cap) if property == KnownProp::MaxWidth => element.max_w(cap),
            Some(cap) => element.max_h(cap),
            None => element,
        },
        KnownProp::PaddingNarrow | KnownProp::FontSizeNarrow if viewport.width >= MEDIUM_WIDTH => {
            element
        }
        KnownProp::BorderRadius => apply_border_radius(element, value, eval_ctx),
        _ => match value_to_points(value, eval_ctx) {
            Some(size) => apply_points(element, node, theme, viewport, property, size),
            None => element,
        },
    }
}

/// Enable OpenType tabular digits so numeric strings align in fixed-width columns.
fn tabular_nums_features() -> FontFeatures {
    FontFeatures::new([(FontFeatureTag::expect_valid(*b"tnum"), 1)])
}

/// Return the two-layer shadow that modal dialogs use.
fn dialog_shadow() -> Vec<gpui::BoxShadow> {
    vec![
        gpui::BoxShadow {
            color: gpui::hsla(0., 0., 0., 0.1),
            offset: gpui::point(gpui::px(0.), gpui::px(20.)),
            blur_radius: gpui::px(25.),
            spread_radius: gpui::px(-5.),
            inset: false,
        },
        gpui::BoxShadow {
            color: gpui::hsla(0., 0., 0., 0.1),
            offset: gpui::point(gpui::px(0.), gpui::px(8.)),
            blur_radius: gpui::px(10.),
            spread_radius: gpui::px(-6.),
            inset: false,
        },
    ]
}

fn apply_fill<E: Styled>(
    mut element: E,
    node: &DesktopNode,
    theme: &CompiledNativeTheme,
    dark: bool,
) -> E {
    if let Some(fill) = selected_fill(node, dark) {
        element = element.bg(fill);
        if let Some(amount) = number(node, theme, KnownProp::FillBorderDarken, dark)
            .filter(|v| (0.0..=1.0).contains(v))
        {
            let mut border = gpui::Hsla::from(fill);
            border.l *= 1.0 - amount;
            element = element.border_color(border);
        }
    }
    element
}

fn inset(value: &LengthT) -> DefiniteLength {
    match value.unit {
        LengthUnit::Percent => relative(value.value / 100.0),
        _ => px(value.value).into(),
    }
}

fn length(value: &LengthT) -> Length {
    match value.unit {
        LengthUnit::Point => px(value.value).into(),
        LengthUnit::Percent => relative(value.value / 100.0).into(),
        _ => Length::Auto,
    }
}

/// Apply one, two, or four corner radii from a compiled `border-radius` value.
fn apply_border_radius<E: Styled>(
    element: E,
    value: &StyleValue,
    eval_ctx: &ThemeEvalContext,
) -> E {
    if let Some(size) = value_to_points(value, eval_ctx) {
        return element.rounded(size);
    }
    let Some(raw) = value.as_text() else {
        return element;
    };
    let mut radii = [px(0.0); 4];
    let mut count = 0usize;
    for token in raw.split_whitespace() {
        let Some(size) = parse_points(token) else {
            return element;
        };
        if count == 4 {
            return element;
        }
        radii[count] = size;
        count += 1;
    }
    match count {
        1 => element.rounded(radii[0]),
        2 => element
            .rounded_tl(radii[0])
            .rounded_tr(radii[1])
            .rounded_br(radii[0])
            .rounded_bl(radii[1]),
        4 => element
            .rounded_tl(radii[0])
            .rounded_tr(radii[1])
            .rounded_br(radii[2])
            .rounded_bl(radii[3]),
        _ => element,
    }
}

/// Parse a non-negative point length from a raw string token such as a class suffix.
pub(super) fn parse_points(value: &str) -> Option<Pixels> {
    value
        .strip_suffix("px")
        .or_else(|| value.strip_suffix("pt"))
        .unwrap_or(value)
        .parse::<f32>()
        .ok()
        .filter(|value| value.is_finite() && *value >= 0.0)
        .map(px)
}

fn apply_points<E: Styled>(
    element: E,
    node: &DesktopNode,
    theme: &CompiledNativeTheme,
    viewport: Viewport,
    property: KnownProp,
    size: Pixels,
) -> E {
    match property {
        KnownProp::Width => element.w(size),
        KnownProp::WidthWide if uses_wide_layout(node, theme, viewport) => element.w(size),
        KnownProp::MinWidthWide if uses_wide_layout(node, theme, viewport) => element.min_w(size),
        KnownProp::Height => element.h(size),
        KnownProp::MinWidth => element.min_w(size),
        KnownProp::FlexBasis => element.flex_basis(size),
        KnownProp::MinHeight => element.min_h(size),
        KnownProp::Padding | KnownProp::PaddingNarrow => element.p(size),
        KnownProp::PaddingHorizontal => element.px(size),
        KnownProp::PaddingLeft => element.pl(size),
        KnownProp::PaddingRight => element.pr(size),
        KnownProp::PaddingVertical => element.py(size),
        KnownProp::PaddingTop => element.pt(size),
        KnownProp::PaddingBottom => element.pb(size),
        KnownProp::MarginTop => element.mt(size),
        KnownProp::MarginBottom => element.mb(size),
        KnownProp::Gap => element.gap(size),
        KnownProp::BorderWidth => element.border(size),
        KnownProp::BorderBottomWidth => element.border_b(size),
        KnownProp::BorderRightWidth => element.border_r(size),
        KnownProp::BorderLeftWidth => element.border_l(size),
        KnownProp::TopRuleWidth => element.border_t(size),
        KnownProp::BorderRadius => element.rounded(size),
        KnownProp::BorderRadiusTop => element.rounded_t(size),
        KnownProp::FontSize | KnownProp::FontSizeNarrow => element.text_size(size),
        KnownProp::LineHeight => element.line_height(size),
        _ => element,
    }
}

/// Adjacent buttons share one border. Only the ends keep their outer corners.
pub(super) fn joined_button<E: Styled>(element: E, node: &DesktopNode) -> E {
    let mut face = element;
    for class in node.classes().split_ascii_whitespace() {
        match class {
            "joined-left" => return face.rounded_r(px(0.)),
            "joined-center" | "joined-right" => {
                face.style().border_widths.left = Some(px(0.).into());
                return if class == "joined-center" {
                    face.rounded(px(0.))
                } else {
                    face.rounded_l(px(0.))
                };
            }
            "joined-top" => return face.rounded_b(px(0.)),
            "joined-middle" | "joined-bottom" => {
                face.style().border_widths.top = Some(px(0.).into());
                return if class == "joined-middle" {
                    face.rounded(px(0.))
                } else {
                    face.rounded_t(px(0.))
                };
            }
            _ => {}
        }
    }
    face
}
