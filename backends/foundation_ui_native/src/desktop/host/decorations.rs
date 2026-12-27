//! Lay out passive badges, markers and status slots on the desktop.

use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

use foundation_theme::compiled::{CompiledNativeTheme, KnownProp, StyleKeyword};
use foundation_ui_wire::Axis;
use gpui::{
    Animation, AnimationExt, AnyElement, App, Bounds, ContentMask, Context, Div, Element,
    ElementId, GlobalElementId, Hsla, InspectorElementId, IntoElement, LayoutId, LineLayout,
    ParentElement, Pixels, Point, Rgba, Role, SpringConfig, SpringState, Stateful,
    StatefulInteractiveElement, Styled, StyledText, TextAlign, Window, WrapBoundary, canvas, div,
    fill, linear_color_stop, linear_gradient, point, px, relative, rgb, rgba, size,
};

use super::{DesktopDirection, DesktopNode, Surface, element, render_context::RenderScope, style};
use crate::desktop::keyboard::has_class;

pub(super) fn badge<'a>(
    view: Stateful<Div>,
    node: &'a DesktopNode,
    surface: &'a Surface,
    scope: RenderScope<'a>,
    cx: &Context<Surface>,
) -> AnyElement {
    let child_scope = scope.enter(node, scope.direction);
    let (contents, indicator) = node
        .children()
        .split_last()
        .filter(|(child, _)| is_badge_indicator(child))
        .map_or((node.children(), None), |(indicator, contents)| {
            (contents, element(indicator, surface, child_scope, cx))
        });
    let marker = node
        .children()
        .last()
        .filter(|child| is_badge_indicator(child));
    let view = if marker.and_then(badge_diameter).is_some() {
        view.self_center()
    } else {
        view.self_start()
    };
    let view = view
        .relative()
        .flex()
        .children(node.text().map(str::to_owned))
        .children(
            contents
                .iter()
                .filter_map(|child| element(child, surface, child_scope, cx)),
        );
    if node
        .children()
        .last()
        .is_some_and(|child| has_class(child, "badge-icon") && !has_class(child, "badge-overlay"))
    {
        let row = match scope.direction {
            DesktopDirection::LeftToRight => view.flex_row(),
            DesktopDirection::RightToLeft => view.flex_row_reverse(),
        };
        return row
            .items_center()
            .gap_1()
            .children(indicator)
            .into_any_element();
    }
    let (top, end) = marker.map_or((px(0.), px(0.)), count_offsets);
    let top = nested_top_limit(contents, marker, &surface.utilities, scope.viewport.dark)
        .map_or(top, |limit| top.min(limit));
    let layer = div().absolute();
    let layer = if marker.is_some_and(|child| has_class(child, "badge-overlay")) {
        layer.bottom_0()
    } else {
        layer.top(top)
    };
    let layer = match scope.direction {
        DesktopDirection::LeftToRight => layer.right(end),
        DesktopDirection::RightToLeft => layer.left(end),
    };
    view.children(indicator.map(|indicator| layer.child(indicator)))
        .into_any_element()
}

// Keep the upper indicator above a nested symbol when both share the same end edge.
fn nested_top_limit(
    contents: &[DesktopNode],
    marker: Option<&DesktopNode>,
    utilities: &CompiledNativeTheme,
    dark: bool,
) -> Option<gpui::Pixels> {
    let [inner] = contents else { return None };
    let [host, symbol] = inner.children() else {
        return None;
    };
    if !has_class(inner, "badge") || !has_class(symbol, "badge-overlay") {
        return None;
    }
    let marker = marker?;
    let upper = if has_class(marker, "badge-dot") {
        px(4.)
    } else if has_class(marker, "badge-count") && badge_diameter(marker).is_some() {
        px(14.)
    } else {
        return None;
    };
    let height = match style::prop(host, utilities, KnownProp::Height, dark) {
        Some(_) => style::points(host, utilities, KnownProp::Height, dark)?,
        None => px(host
            .height()
            .filter(|h| h.unit == foundation_ui_wire::LengthUnit::Point)?
            .value),
    };
    Some(height - px(badge_diameter(symbol)?) - upper)
}

fn badge_diameter(node: &DesktopNode) -> Option<f32> {
    let large = has_class(node, "badge-large");
    if large {
        Some(24.)
    } else if has_class(node, "badge-medium") {
        Some(16.)
    } else if has_class(node, "badge-small") || has_class(node, "badge-xsmall") {
        Some(10.)
    } else {
        None
    }
}

// The overhang follows the displayed digits and the optional plus sign.
fn count_offsets(node: &DesktopNode) -> (gpui::Pixels, gpui::Pixels) {
    if !has_class(node, "badge-count") {
        return (px(0.), px(0.));
    }
    let length = node.text().map_or(0, str::len);
    if has_class(node, "badge-large") {
        (px(2.), px(-1.) * length)
    } else if has_class(node, "badge-medium") {
        (px(-3.), px(-3.) * length)
    } else if has_class(node, "badge-small") || has_class(node, "badge-xsmall") {
        (px(-4.), px(-4.) * length)
    } else {
        (px(0.), px(0.))
    }
}

fn is_badge_indicator(node: &DesktopNode) -> bool {
    ["badge-count", "badge-icon", "badge-dot"]
        .into_iter()
        .any(|class| has_class(node, class))
}

pub(super) fn description_border(
    view: Stateful<Div>,
    node: &DesktopNode,
    utilities: &CompiledNativeTheme,
    viewport: style::Viewport,
) -> Stateful<Div> {
    let color = style::color(node, utilities, KnownProp::BorderColor, viewport.dark)
        .unwrap_or_else(|| {
            rgb(if viewport.dark {
                0x0057_6070
            } else {
                0x00ab_b6c7
            })
        });
    let horizontal = || div().absolute().left_0().right_0().h(px(1.)).bg(color);
    let vertical = || div().absolute().top_0().bottom_0().w(px(1.)).bg(color);
    view.relative()
        .p_2()
        .child(horizontal().top_0())
        .child(horizontal().bottom_0())
        .child(vertical().left_0())
        .child(vertical().right_0())
}

pub(super) fn badge_indicator(
    view: Stateful<Div>,
    node: &DesktopNode,
    dark: bool,
) -> Stateful<Div> {
    if !is_badge_indicator(node) {
        return view;
    }
    let color = if has_class(node, "badge-green") {
        0x0016_a34a
    } else if has_class(node, "badge-cyan") {
        0x0008_91b2
    } else if has_class(node, "badge-yellow") {
        0x00ca_8a04
    } else if has_class(node, "badge-red") {
        0x00dc_2626
    } else if has_class(node, "badge-blue") {
        0x0025_63eb
    } else if dark {
        0x005c_79c9
    } else {
        0x0028_4d9c
    };
    let diameter = badge_diameter(node);
    if has_class(node, "badge-dot") {
        if diameter.is_some() || node.classes().split_whitespace().count() > 1 {
            return view
                .size(px(4.))
                .rounded_full()
                .bg(rgb(color))
                .text_color(gpui::transparent_black())
                .overflow_hidden();
        }
        return view
            .text_xs()
            .text_color(rgb(if dark { 0x008f_a8fd } else { color }));
    }
    let view = view
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_xs()
        .bg(rgb(color))
        .text_color(gpui::white());
    match diameter {
        Some(side) if has_class(node, "badge-icon") => view
            .size(px(side))
            .border_1()
            .border_color(rgb(if dark { 0x000a_0a0a } else { 0x00ff_ffff })),
        Some(_) => view
            .px(px(2.))
            .min_w(px(14.))
            .h(px(14.))
            .whitespace_nowrap()
            .text_size(px(10.))
            .line_height(relative(1.)),
        None => view.px_1(),
    }
}

pub(super) fn status_bar<'a>(
    view: Stateful<Div>,
    node: &'a DesktopNode,
    surface: &'a Surface,
    scope: RenderScope<'a>,
    cx: &Context<Surface>,
) -> AnyElement {
    let both = has_class(node, "status-bar-both-ends");
    let has_start = both || has_class(node, "status-bar-start");
    let has_end = both || has_class(node, "status-bar-end");
    let mut children = node.children();
    let start = if has_start {
        children.split_off_first()
    } else {
        None
    };
    let end = if has_end {
        children.split_off_last()
    } else {
        None
    };
    let child_scope = scope.enter(node, scope.direction);
    let render = |child| element(child, surface, child_scope, cx);
    let view = view.flex().items_center().min_w_0();
    let view = match scope.direction {
        DesktopDirection::LeftToRight => view.flex_row(),
        DesktopDirection::RightToLeft => view.flex_row_reverse(),
    };
    let center = div()
        .flex()
        .flex_1()
        .items_center()
        .min_w_0()
        .overflow_hidden();
    let center = if both {
        center.justify_center()
    } else if has_start == (scope.direction == DesktopDirection::LeftToRight) {
        center.justify_end()
    } else {
        center.justify_start()
    };
    let slot = |child| {
        div()
            .flex()
            .items_center()
            .min_w_0()
            .overflow_hidden()
            .children(render(child))
    };
    view.children(start.map(slot))
        .child(center.children(children.first().and_then(render)))
        .children(end.map(slot))
        .into_any_element()
}

pub(super) fn marker<'a>(
    view: Stateful<Div>,
    node: &'a DesktopNode,
    surface: &'a Surface,
    scope: RenderScope<'a>,
    cx: &Context<Surface>,
) -> AnyElement {
    let center = has_class(node, "marker-center");
    let end = has_class(node, "marker-end");
    let separator = has_class(node, "marker-separator");
    let line_child_color = node
        .children()
        .iter()
        .find(|child| has_class(child, "marker-line"))
        .and_then(|line| {
            style::color(
                line,
                &surface.utilities,
                KnownProp::Background,
                scope.viewport.dark,
            )
            .or_else(|| {
                style::color(
                    line,
                    &surface.utilities,
                    KnownProp::BorderColor,
                    scope.viewport.dark,
                )
            })
        });
    let has_styled_line_children = line_child_color.is_some();
    let color = style::color(
        node,
        &surface.utilities,
        KnownProp::BorderColor,
        scope.viewport.dark,
    )
    .or(line_child_color)
    .unwrap_or_else(|| {
        rgb(if scope.viewport.dark {
            0x0027_272a
        } else {
            0x00e5_e5e5
        })
    });
    let line = || div().flex_1().min_w_0().h(px(1.)).bg(color);
    let rtl = scope.direction == DesktopDirection::RightToLeft;
    let view = view.flex().items_center().gap_2().min_w_0();
    let view = if rtl {
        view.flex_row_reverse()
    } else {
        view.flex_row()
    };
    let view = if center {
        view.justify_center()
    } else if end == rtl {
        view.justify_start()
    } else {
        view.justify_end()
    };
    let border = has_class(node, "marker-border");
    let view = if border { view.relative().pb_2() } else { view };
    let child_scope = scope.enter(node, scope.direction);
    view.children((separator && !has_styled_line_children && (center || end)).then(line))
        .children(
            node.children()
                .iter()
                .filter_map(|child| element(child, surface, child_scope, cx)),
        )
        .children((separator && !has_styled_line_children && !end).then(line))
        .children(border.then(|| {
            div()
                .absolute()
                .bottom_0()
                .left_0()
                .right_0()
                .h(px(1.))
                .bg(color)
        }))
        .into_any_element()
}

fn spinner_dots(view: Stateful<Div>, extent: f32, color: Rgba, phase: f32) -> Stateful<Div> {
    const DOTS: [(f32, f32); 8] = [
        (0.5, 0.125),
        (0.765, 0.235),
        (0.875, 0.5),
        (0.765, 0.765),
        (0.5, 0.875),
        (0.235, 0.765),
        (0.125, 0.5),
        (0.235, 0.235),
    ];
    let radius = extent / 8.;
    let count = 8.0_f32;
    view.children(DOTS.into_iter().enumerate().map(|(index, (x, y))| {
        #[expect(
            clippy::cast_precision_loss,
            reason = "The dot index is bounded by the fixed dot count"
        )]
        let distance = (phase - index as f32).rem_euclid(count);
        let opacity = (1.0 - distance * 0.10).clamp(0.2, 1.0);
        div()
            .absolute()
            .left(px(x * extent - radius))
            .top(px(y * extent - radius))
            .size(px(radius * 2.))
            .rounded_full()
            .bg(color.alpha(opacity))
    }))
}

pub(super) fn spinner(
    view: Stateful<Div>,
    node: &DesktopNode,
    dark: bool,
    reduced: bool,
) -> AnyElement {
    let extent = if has_class(node, "spinner-compact") {
        12.
    } else {
        16.
    };
    let color = rgb(if dark { 0x00ad_bdff } else { 0x0028_4d9c });
    let base = view
        .role(Role::Status)
        .aria_label(node.label().unwrap_or_default().to_owned())
        .relative()
        .size(px(extent))
        .flex_none();
    if reduced || has_class(node, "static-preview") {
        return spinner_dots(base, extent, color, 0.0).into_any_element();
    }
    base.with_animation(
        ("foundation-spinner", node.id() as usize),
        Animation::new(Duration::from_millis(800))
            .repeat()
            .with_easing(gpui::ease_in_out),
        move |view, progress| spinner_dots(view, extent, color, progress * 8.0),
    )
    .into_any_element()
}

const SHIMMER_LAYER_COUNT: usize = 12;
const DEFAULT_SHIMMER_SPREAD: f32 = 0.3;
/// Lightness gap below which a highlight matches the base text too closely.
const MIN_HIGHLIGHT_LIGHTNESS_GAP: f32 = 0.1;

#[derive(Clone, Copy)]
enum ShimmerGlyphSpread {
    Relative(f32),
    Absolute(f32),
}

/// Paint an animated highlight over glyphs laid out by `StyledText`.
///
/// Matches `gpui-kit`'s `ShimmerGlyphs` by keeping `StyledText` as the layout
/// owner and painting 12 nested clipped highlight layers over shaped glyphs.
struct ShimmerGlyphs {
    text: StyledText,
    highlight_color: Option<Hsla>,
    background: Hsla,
    foreground: Hsla,
    dark: bool,
    spread: ShimmerGlyphSpread,
    phase: f32,
}

impl ShimmerGlyphs {
    fn paint_highlight(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let masks = std::array::from_fn::<_, SHIMMER_LAYER_COUNT, _>(|layer| {
            shimmer_band_bounds(bounds, self.phase, self.spread, layer)
                .map(|band| ContentMask { bounds: band })
        });
        if masks.iter().all(Option::is_none) {
            return;
        }

        let color = shimmer_highlight_color(
            window.text_style().color,
            self.background,
            self.foreground,
            self.dark,
            self.highlight_color,
        );
        let layout = self.text.layout();
        let line_height = layout.line_height();
        let text_align = window.text_style().text_align;
        let mut line_origin = bounds.origin;

        window.paint_layer(|window| {
            for wrapped_line in layout.line_layouts() {
                let line = &wrapped_line.unwrapped_layout;
                let baseline_offset = point(
                    px(0.),
                    (line_height - line.ascent - line.descent) / 2. + line.ascent,
                );
                let mut wraps = wrapped_line.wrap_boundaries.iter().peekable();
                let mut glyph_origin = point(
                    shimmer_aligned_origin_x(
                        line_origin,
                        bounds.size.width,
                        px(0.),
                        text_align,
                        line,
                        wraps.peek().copied(),
                    ),
                    line_origin.y,
                );
                let mut previous_glyph_position = Point::default();

                for (run_index, run) in line.runs.iter().enumerate() {
                    let glyph_size = cx
                        .text_system()
                        .bounding_box(run.font_id, line.font_size)
                        .size;

                    for (glyph_index, glyph) in run.glyphs.iter().enumerate() {
                        glyph_origin.x += glyph.position.x - previous_glyph_position.x;

                        if wraps.peek().is_some_and(|wrap| {
                            wrap.run_ix == run_index && wrap.glyph_ix == glyph_index
                        }) {
                            wraps.next();
                            glyph_origin.x = shimmer_aligned_origin_x(
                                line_origin,
                                bounds.size.width,
                                glyph.position.x,
                                text_align,
                                line,
                                wraps.peek().copied(),
                            );
                            glyph_origin.y += line_height;
                        }

                        previous_glyph_position = glyph.position;

                        if glyph.is_emoji {
                            continue;
                        }

                        let glyph_bounds = Bounds::new(glyph_origin, glyph_size);
                        let paint_origin =
                            glyph_origin + baseline_offset + point(px(0.), glyph.position.y);

                        for mask in masks.iter().flatten() {
                            if !glyph_bounds.intersects(&mask.bounds) {
                                continue;
                            }

                            window.with_content_mask(Some(*mask), |window| {
                                let _ = window.paint_glyph(
                                    paint_origin,
                                    run.font_id,
                                    glyph.id,
                                    line.font_size,
                                    color,
                                );
                            });
                        }
                    }
                }

                line_origin.y += wrapped_line.size(line_height).height;
            }
        });
    }
}

impl Element for ShimmerGlyphs {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        global_id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.text
            .request_layout(global_id, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        global_id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.text
            .prepaint(global_id, inspector_id, bounds, layout, window, cx);
    }

    fn paint(
        &mut self,
        global_id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.text.paint(
            global_id,
            inspector_id,
            bounds,
            layout,
            prepaint,
            window,
            cx,
        );
        self.paint_highlight(bounds, window, cx);
    }
}

fn srgb_to_linear(channel: f32) -> f32 {
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(channel: f32) -> f32 {
    if channel <= 0.003_130_8 {
        channel * 12.92
    } else {
        1.055 * channel.powf(1.0 / 2.4) - 0.055
    }
}

fn rgb_to_oklab(color: Rgba) -> (f32, f32, f32) {
    let lr = srgb_to_linear(color.r);
    let lg = srgb_to_linear(color.g);
    let lb = srgb_to_linear(color.b);

    let l = 0.412_221_47 * lr + 0.536_332_55 * lg + 0.051_445_995 * lb;
    let m = 0.211_903_5 * lr + 0.680_699_5 * lg + 0.107_396_96 * lb;
    let s = 0.088_302_46 * lr + 0.281_718_84 * lg + 0.629_978_7 * lb;

    let l_root = l.cbrt();
    let m_root = m.cbrt();
    let s_root = s.cbrt();

    let l_val = 0.210_454_26 * l_root + 0.793_617_8 * m_root - 0.004_072_047 * s_root;
    let a_val = 1.977_998_5 * l_root - 2.428_592_2 * m_root + 0.450_593_7 * s_root;
    let b_val = 0.025_904_037 * l_root + 0.782_771_77 * m_root - 0.808_675_77 * s_root;

    (l_val, a_val, b_val)
}

fn oklab_to_rgb(l_val: f32, a_val: f32, b_val: f32) -> Rgba {
    let l_root = l_val + 0.396_337_78 * a_val + 0.215_803_76 * b_val;
    let m_root = l_val - 0.105_561_35 * a_val - 0.063_854_17 * b_val;
    let s_root = l_val - 0.089_484_18 * a_val - 1.291_485_5 * b_val;

    let l = l_root * l_root * l_root;
    let m = m_root * m_root * m_root;
    let s = s_root * s_root * s_root;

    let lr = 4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s;
    let lg = -1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s;
    let lb = -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s;

    Rgba {
        r: linear_to_srgb(lr).clamp(0.0, 1.0),
        g: linear_to_srgb(lg).clamp(0.0, 1.0),
        b: linear_to_srgb(lb).clamp(0.0, 1.0),
        a: 1.0,
    }
}

/// Mix two colors in premultiplied Oklab space, matching `gpui-kit`'s `mix_oklab`.
fn mix_oklab(base: Hsla, other: Hsla, factor: f32) -> Hsla {
    let factor = factor.clamp(0.0, 1.0);
    let inv = 1.0 - factor;
    let result_alpha = base.a * factor + other.a * inv;
    if result_alpha == 0.0 {
        return Hsla {
            h: 0.0,
            s: 0.0,
            l: 0.0,
            a: 0.0,
        };
    }

    let (l1, a1, b1) = rgb_to_oklab(base.to_rgb());
    let (l2, a2, b2) = rgb_to_oklab(other.to_rgb());

    let l_pm = (l1 * base.a) * factor + (l2 * other.a) * inv;
    let a_pm = (a1 * base.a) * factor + (a2 * other.a) * inv;
    let b_pm = (b1 * base.a) * factor + (b2 * other.a) * inv;

    let mut mixed = oklab_to_rgb(
        l_pm / result_alpha,
        a_pm / result_alpha,
        b_pm / result_alpha,
    );
    mixed.a = result_alpha;
    mixed.into()
}

fn shimmer_highlight_color(
    text: Hsla,
    background: Hsla,
    foreground: Hsla,
    dark: bool,
    override_color: Option<Hsla>,
) -> Hsla {
    let highlight = override_color.unwrap_or_else(|| {
        let (target, opposite) = if dark {
            (foreground, background)
        } else {
            (background, foreground)
        };
        let target = if (target.l - text.l).abs() < MIN_HIGHLIGHT_LIGHTNESS_GAP {
            opposite
        } else {
            target
        };
        mix_oklab(text, target, 0.2)
    });
    let peak_opacity: f32 = if dark { 0.6 } else { 0.75 };
    #[expect(
        clippy::cast_precision_loss,
        reason = "SHIMMER_LAYER_COUNT is 12 and fits exactly in f32"
    )]
    let layer_opacity = 1.0 - (1.0 - peak_opacity).powf(1.0 / SHIMMER_LAYER_COUNT as f32);

    Hsla {
        a: highlight.a * layer_opacity.clamp(0.0, 1.0),
        ..highlight
    }
}

fn shimmer_band_bounds(
    bounds: Bounds<Pixels>,
    phase: f32,
    spread: ShimmerGlyphSpread,
    layer: usize,
) -> Option<Bounds<Pixels>> {
    let width = f32::from(bounds.size.width);

    if width <= 0.0 || bounds.size.height <= px(0.) || layer >= SHIMMER_LAYER_COUNT {
        return None;
    }

    let half_width = match spread {
        ShimmerGlyphSpread::Relative(fraction) => width * fraction,
        ShimmerGlyphSpread::Absolute(length) => length,
    };
    let padding = half_width / width + 0.05;
    let center = phase.mul_add(1.0 + padding * 2.0, -padding) * width;
    #[expect(
        clippy::cast_precision_loss,
        reason = "layer and SHIMMER_LAYER_COUNT are at most 12 and fit exactly in f32"
    )]
    let radius = half_width * (1.0 - layer as f32 / SHIMMER_LAYER_COUNT as f32);
    let left = (center - radius).max(0.0);
    let right = (center + radius).min(width);

    (right > left).then(|| {
        Bounds::new(
            point(bounds.origin.x + px(left), bounds.origin.y),
            size(px(right - left), bounds.size.height),
        )
    })
}

fn shimmer_aligned_origin_x(
    origin: Point<Pixels>,
    align_width: Pixels,
    previous_glyph_x: Pixels,
    align: TextAlign,
    layout: &LineLayout,
    next_wrap: Option<&WrapBoundary>,
) -> Pixels {
    let line_end = next_wrap.map_or(layout.width, |wrap| {
        layout.runs[wrap.run_ix].glyphs[wrap.glyph_ix].position.x
    });
    let line_width = line_end - previous_glyph_x;

    match align {
        TextAlign::Left => origin.x,
        TextAlign::Center => (origin.x * 2. + align_width - line_width) / 2.,
        TextAlign::Right => origin.x + align_width - line_width,
    }
}

#[derive(Clone, Copy)]
struct ShimmerTiming {
    duration_ms: u64,
    spread_px: Option<f32>,
    spread: f32,
    reverse: bool,
    once: bool,
    custom_color: Option<Rgba>,
    anim_id: (&'static str, usize),
}

fn parse_shimmer_timing(
    node: &DesktopNode,
    direction: DesktopDirection,
    dark: bool,
    utilities: &CompiledNativeTheme,
    default_duration_ms: u64,
) -> ShimmerTiming {
    let reverse = (direction == DesktopDirection::RightToLeft)
        != (has_class(node, "shimmer-reverse")
            || style::keyword(node, utilities, KnownProp::ShimmerDirection, dark)
                == Some(StyleKeyword::Reverse));
    let duration_ms = node
        .classes()
        .split_ascii_whitespace()
        .find_map(|token| {
            token
                .strip_prefix("shimmer-duration-ms-")?
                .parse::<u64>()
                .ok()
        })
        .or_else(|| style::custom_int(node, utilities, "shimmer-duration-ms", dark))
        .filter(|ms| *ms > 0)
        .unwrap_or(default_duration_ms)
        .max(1);
    let spread_px = node
        .classes()
        .split_ascii_whitespace()
        .find_map(|token| {
            token
                .strip_prefix("shimmer-spread-px-")?
                .parse::<f32>()
                .ok()
        })
        .or_else(|| style::custom_number(node, utilities, "shimmer-spread-px", dark))
        .filter(|value| value.is_finite() && *value > 0.0);
    let spread = node
        .classes()
        .split_ascii_whitespace()
        .find_map(|token| {
            token
                .strip_prefix("shimmer-spread-rel-")?
                .parse::<f32>()
                .ok()
                .map(|v| v / 1000.0)
        })
        .or_else(|| style::number(node, utilities, KnownProp::ShimmerSpread, dark))
        .filter(|v| v.is_finite() && (0.0..=1.0).contains(v))
        .unwrap_or(DEFAULT_SHIMMER_SPREAD);
    let custom_color = node.classes().split_ascii_whitespace().find_map(|token| {
        let hex = token.strip_prefix("shimmer-color-hex-")?;
        (hex.len() == 8)
            .then(|| u32::from_str_radix(hex, 16).ok())
            .flatten()
            .map(rgba)
    });
    let once = has_class(node, "shimmer-once");
    let generation = node
        .classes()
        .split_ascii_whitespace()
        .find_map(|token| token.strip_prefix("shimmer-gen-")?.parse::<usize>().ok())
        .unwrap_or(0);
    let anim_id = (
        "foundation-shimmer",
        (node.id() as usize) ^ (generation << 20),
    );
    ShimmerTiming {
        duration_ms,
        spread_px,
        spread,
        reverse,
        once,
        custom_color,
        anim_id,
    }
}

fn shimmer_gradient(
    view: Stateful<Div>,
    node: &DesktopNode,
    text: String,
    dark: bool,
    utilities: &CompiledNativeTheme,
    timing: ShimmerTiming,
) -> AnyElement {
    let color = if has_class(node, "shimmer-color-primary") {
        rgb(if dark { 0x00fa_fafa } else { 0x0017_1717 })
    } else if has_class(node, "shimmer-color-success") {
        rgb(if dark { 0x004a_de80 } else { 0x0022_c55e })
    } else if let Some(color) = timing.custom_color {
        color
    } else {
        style::color(node, utilities, KnownProp::ShimmerColor, dark)
            .unwrap_or_else(|| rgb(if dark { 0x0081_95d5 } else { 0x0077_99ea }))
    };
    let mut anim = Animation::new(Duration::from_millis(timing.duration_ms));
    if !timing.once {
        anim = anim.repeat();
    }
    let band = div().absolute().top_0().h_full().bg(linear_gradient(
        90.,
        linear_color_stop(color.alpha(0.), 0.),
        linear_color_stop(color.alpha(0.45), 1.),
    ));
    let band = if let Some(half_px) = timing.spread_px {
        band.w(px(half_px * 2.0))
    } else {
        band.w(relative(timing.spread))
    };
    let reverse = timing.reverse;
    let spread_px = timing.spread_px;
    let spread = timing.spread;
    view.relative()
        .min_w_0()
        .overflow_hidden()
        .child(text)
        .child(
            band.with_animation(timing.anim_id, anim, move |sweep, progress| {
                let progress = if reverse { 1. - progress } else { progress };
                // Keep a sliver inside the clipped box at t = 0 so the sweep paints immediately.
                let progress = 0.01 + 0.98 * progress;
                if let Some(half_px) = spread_px {
                    sweep.left(relative(progress)).ml(px(-half_px))
                } else {
                    sweep.left(relative(progress * (1. + spread) - spread))
                }
            }),
        )
        .into_any_element()
}

pub(super) fn shimmer(
    view: Stateful<Div>,
    node: &DesktopNode,
    direction: DesktopDirection,
    dark: bool,
    utilities: &CompiledNativeTheme,
    reduced: bool,
) -> AnyElement {
    let text = node.text().unwrap_or_default().to_owned();
    let gradient_variant = has_class(node, "shimmer-gradient");
    if reduced || has_class(node, "static-preview") || !has_class(node, "shimmer-running") {
        return if gradient_variant {
            view.relative()
                .min_w_0()
                .overflow_hidden()
                .child(text)
                .into_any_element()
        } else {
            view.min_w_0()
                .child(StyledText::new(text))
                .into_any_element()
        };
    }

    let default_duration_ms = if gradient_variant { 950 } else { 2000 };
    let timing = parse_shimmer_timing(node, direction, dark, utilities, default_duration_ms);
    if gradient_variant {
        return shimmer_gradient(view, node, text, dark, utilities, timing);
    }

    let highlight_color = if has_class(node, "shimmer-color-primary") {
        Some(Hsla::from(rgb(if dark {
            0x00fa_fafa
        } else {
            0x0017_1717
        })))
    } else if has_class(node, "shimmer-color-success") {
        Some(Hsla::from(rgb(if dark {
            0x004a_de80
        } else {
            0x0022_c55e
        })))
    } else if let Some(color) = timing.custom_color {
        Some(Hsla::from(color))
    } else {
        style::color(node, utilities, KnownProp::ShimmerColor, dark).map(Hsla::from)
    };
    let glyph_spread = timing.spread_px.map_or_else(
        || ShimmerGlyphSpread::Relative(timing.spread.clamp(0.05, 1.0)),
        |length| ShimmerGlyphSpread::Absolute(length.max(1.0)),
    );
    let background = Hsla::from(rgb(if dark { 0x000a_0a0a } else { 0x00ff_ffff }));
    let foreground = Hsla::from(rgb(if dark { 0x00fa_fafa } else { 0x000a_0a0a }));
    let anim = if timing.once {
        Animation::new(Duration::from_millis(timing.duration_ms))
    } else {
        Animation::new(Duration::from_millis(timing.duration_ms)).repeat_synced()
    };
    let reverse = timing.reverse;
    let glyphs = ShimmerGlyphs {
        text: StyledText::new(text),
        highlight_color,
        background,
        foreground,
        dark,
        spread: glyph_spread,
        phase: 0.0,
    }
    .with_animation(timing.anim_id, anim, move |mut this, phase| {
        this.phase = if reverse { 1.0 - phase } else { phase };
        this
    });

    view.min_w_0().child(glyphs).into_any_element()
}

pub(super) fn skeleton(
    view: Stateful<Div>,
    node: &DesktopNode,
    dark: bool,
    reduced: bool,
) -> AnyElement {
    let base = rgb(if dark { 0x0027_272a } else { 0x00f5_f5f5 });
    let view = if has_class(node, "skeleton-circle") {
        view.rounded_full()
    } else {
        view.rounded(px(6.0))
    };
    if reduced || has_class(node, "static-preview") || !has_class(node, "skeleton-pulse") {
        return view.bg(base).into_any_element();
    }
    view.with_animation(
        ("foundation-skeleton", node.id() as usize),
        Animation::new(Duration::from_millis(2000))
            .repeat()
            .with_easing(gpui::ease_in_out),
        move |shape, progress| {
            let pulse = 1.0 - 0.5 * (1.0 - (2.0 * progress - 1.0).abs());
            shape.bg(base.alpha(pulse))
        },
    )
    .into_any_element()
}

pub(super) fn separator<'a>(
    mut view: Stateful<Div>,
    node: &'a DesktopNode,
    surface: &'a Surface,
    scope: RenderScope<'a>,
    cx: &Context<Surface>,
) -> AnyElement {
    let vertical = has_class(node, "separator-vertical") || node.axis() == Axis::Vertical;
    let dashed = has_class(node, "separator-dashed");
    let color = style::color(
        node,
        &surface.utilities,
        KnownProp::BorderColor,
        scope.viewport.dark,
    )
    .unwrap_or_else(|| {
        rgb(if scope.viewport.dark {
            0x0027_272a
        } else {
            0x00e2_e2e2
        })
    });
    if vertical {
        if node.height().is_none()
            && style::prop(
                node,
                &surface.utilities,
                KnownProp::Height,
                scope.viewport.dark,
            )
            .is_none()
        {
            view = view.self_stretch().min_h(px(12.));
        }
        view = view.flex().flex_col().items_center().min_h_0();
    } else {
        if node.width().is_none()
            && style::prop(
                node,
                &surface.utilities,
                KnownProp::Width,
                scope.viewport.dark,
            )
            .is_none()
        {
            view = view.w_full();
        }
        view = view.flex().flex_row().items_center().min_w_0();
    }
    let line = || separator_line(vertical, dashed, color);
    if node.children().is_empty() {
        return view.child(line()).into_any_element();
    }
    let child_scope = scope.enter(node, scope.direction);
    view.child(line())
        .children(node.children().iter().filter_map(|child| {
            element(child, surface, child_scope, cx)
                .map(|label| div().flex_none().px(px(8.)).py(px(4.)).child(label))
        }))
        .child(line())
        .into_any_element()
}

fn separator_line(vertical: bool, dashed: bool, color: Rgba) -> Div {
    if !dashed {
        return if vertical {
            div().flex_1().min_h_0().w(px(1.)).bg(color)
        } else {
            div().flex_1().min_w_0().h(px(1.)).bg(color)
        };
    }
    let painter = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            if vertical {
                let mut y = 0.0_f32;
                let height = f32::from(bounds.size.height);
                while y < height {
                    let dash = (height - y).min(4.0);
                    window.paint_quad(fill(
                        Bounds::new(
                            point(bounds.left(), bounds.top() + px(y)),
                            size(px(1.), px(dash)),
                        ),
                        color,
                    ));
                    y += 6.0;
                }
            } else {
                let mut x = 0.0_f32;
                let width = f32::from(bounds.size.width);
                while x < width {
                    let dash = (width - x).min(4.0);
                    window.paint_quad(fill(
                        Bounds::new(
                            point(bounds.left() + px(x), bounds.top()),
                            size(px(dash), px(1.)),
                        ),
                        color,
                    ));
                    x += 6.0;
                }
            }
        },
    )
    .size_full();
    if vertical {
        div().flex_1().min_h_0().w(px(1.)).child(painter)
    } else {
        div().flex_1().min_w_0().h(px(1.)).child(painter)
    }
}

#[derive(Default)]
pub(super) struct ShellMotions(BTreeMap<String, ShellMotionTrack>);

#[derive(Clone, Copy)]
struct ScalarTrack {
    position: f32,
    start: f32,
    target: f32,
    velocity: f32,
    started: Instant,
}

impl ScalarTrack {
    fn at(value: f32, now: Instant) -> Self {
        Self {
            position: value,
            start: value,
            target: value,
            velocity: 0.0,
            started: now,
        }
    }

    fn retarget(&mut self, target: f32, now: Instant) -> bool {
        if (self.target - target).abs() > 0.0001 {
            self.start = self.position;
            self.target = target;
            self.started = now;
            true
        } else {
            false
        }
    }

    fn step_transition(&mut self, duration_secs: f32, ease_in_out: bool, now: Instant) -> bool {
        if (self.start - self.target).abs() <= 0.0001 {
            self.position = self.target;
            self.velocity = 0.0;
            return true;
        }
        let elapsed = now.saturating_duration_since(self.started).as_secs_f32();
        let t = (elapsed / duration_secs).clamp(0.0, 1.0);
        let eased = if ease_in_out {
            if t < 0.5 {
                2.0 * t * t
            } else {
                1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
            }
        } else {
            1.0 - (1.0 - t).powi(3)
        };
        self.position = self.start + (self.target - self.start) * eased;
        self.velocity = 0.0;
        if t >= 1.0 {
            self.position = self.target;
            true
        } else {
            false
        }
    }

    fn step_spring(&mut self, response_secs: f32, damping: f32, dt: f32) -> bool {
        if (self.position - self.target).abs() <= 0.001 && self.velocity.abs() <= 0.001 {
            self.position = self.target;
            self.velocity = 0.0;
            return true;
        }
        let omega = std::f32::consts::TAU / response_secs;
        let config = SpringConfig::new(omega * omega, 2.0 * damping * omega, 1.0);
        let state = config.step(
            SpringState {
                position: self.position,
                velocity: self.velocity,
            },
            self.target,
            dt,
        );
        self.position = state.position;
        self.velocity = state.velocity;
        if config.is_settled(state, self.target, 0.001) {
            self.position = self.target;
            self.velocity = 0.0;
            true
        } else {
            false
        }
    }
}

struct ShellMotionTrack {
    generation: Option<String>,
    left: ScalarTrack,
    width: ScalarTrack,
    opacity: ScalarTrack,
    updated: Instant,
}

impl ShellMotions {
    pub(super) fn update(&mut self, root: &DesktopNode, window: &mut Window, cx: &App) {
        let mut previous = std::mem::take(&mut self.0);
        self.visit(root, &mut previous, window, cx, false);
    }

    fn visit(
        &mut self,
        node: &DesktopNode,
        previous: &mut BTreeMap<String, ShellMotionTrack>,
        window: &mut Window,
        cx: &App,
        static_preview: bool,
    ) {
        let static_preview = static_preview || has_class(node, "static-preview");
        if has_class(node, "shell-motion-card") {
            if let Some(name) = node.name() {
                let active = has_class(node, "shell-motion-active");
                let spring = has_class(node, "shell-motion-spring");
                let generation = node
                    .classes()
                    .split_ascii_whitespace()
                    .find(|class| class.starts_with("shell-motion-gen-"))
                    .map(str::to_owned);
                let (target_left, target_width, target_opacity) = if active {
                    (200.0_f32, 148.0_f32, 1.0_f32)
                } else {
                    (20.0_f32, 132.0_f32, 0.72_f32)
                };
                let now = cx.background_executor().now();
                let mut track = previous
                    .remove(name)
                    .filter(|existing| existing.generation == generation)
                    .unwrap_or_else(|| ShellMotionTrack {
                        generation: generation.clone(),
                        left: ScalarTrack::at(target_left, now),
                        width: ScalarTrack::at(target_width, now),
                        opacity: ScalarTrack::at(target_opacity, now),
                        updated: now,
                    });
                let retargeted = track.left.retarget(target_left, now)
                    | track.width.retarget(target_width, now)
                    | track.opacity.retarget(target_opacity, now);
                if cx.reduce_motion() || static_preview {
                    track.left = ScalarTrack::at(target_left, now);
                    track.width = ScalarTrack::at(target_width, now);
                    track.opacity = ScalarTrack::at(target_opacity, now);
                } else {
                    let settled = if retargeted {
                        false
                    } else if spring {
                        // Clamp dt to 50 ms so an idle gap or frame hitch never teleports the spring.
                        let dt = now
                            .saturating_duration_since(track.updated)
                            .as_secs_f32()
                            .min(0.05);
                        let s1 = track.left.step_spring(0.360, 0.72, dt);
                        let s2 = track.width.step_spring(0.300, 0.80, dt);
                        let s3 = track.opacity.step_spring(0.220, 1.00, dt);
                        s1 && s2 && s3
                    } else {
                        let s1 = track.left.step_transition(0.340, true, now);
                        let s2 = track.width.step_transition(0.260, false, now);
                        let s3 = track.opacity.step_transition(0.180, false, now);
                        s1 && s2 && s3
                    };
                    if !settled {
                        window.request_animation_frame();
                    }
                }
                track.updated = now;
                self.0.insert(name.to_owned(), track);
            }
        }
        for child in node.children() {
            self.visit(child, previous, window, cx, static_preview);
        }
    }

    fn values(&self, name: &str) -> Option<(f32, f32, f32)> {
        self.0.get(name).map(|track| {
            (
                track.left.position,
                track.width.position,
                track.opacity.position,
            )
        })
    }
}

pub(super) fn shell_motion_card<'a>(
    view: Stateful<Div>,
    node: &'a DesktopNode,
    surface: &'a Surface,
    scope: RenderScope<'a>,
    cx: &Context<Surface>,
) -> AnyElement {
    let active = has_class(node, "shell-motion-active");
    let (default_left, default_width, default_opacity) = if active {
        (200.0_f32, 148.0_f32, 1.0_f32)
    } else {
        (20.0_f32, 132.0_f32, 0.72_f32)
    };
    let (left, width, opacity) = node
        .name()
        .and_then(|name| surface.shell_motions.values(name))
        .unwrap_or((default_left, default_width, default_opacity));
    let child_scope = scope.enter(node, scope.direction);
    view.absolute()
        .left(px(left))
        .top(px(48.))
        .w(px(width))
        .h(px(80.))
        .opacity(opacity)
        .flex()
        .flex_col()
        .children(
            node.children()
                .iter()
                .filter_map(|child| element(child, surface, child_scope, cx)),
        )
        .into_any_element()
}
