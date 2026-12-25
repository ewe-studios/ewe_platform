//! Lay out passive badges, markers and status slots on the desktop.

use std::time::Duration;

use foundation_theme::NativeStyleValues;
use gpui::{
    div, linear_color_stop, linear_gradient, px, relative, rgb, Animation, AnimationExt,
    AnyElement, Context, Div, IntoElement, ParentElement, Role, Stateful,
    StatefulInteractiveElement, Styled,
};

use super::{element, style, DesktopDirection, DesktopNode, Surface};
use crate::desktop::keyboard::has_class;

pub(super) fn badge(
    view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    viewport: style::Viewport,
    direction: DesktopDirection,
    cx: &Context<Surface>,
) -> AnyElement {
    let (contents, indicator) = node
        .children()
        .split_last()
        .filter(|(child, _)| is_badge_indicator(child))
        .map_or((node.children(), None), |(indicator, contents)| {
            (
                contents,
                element(indicator, surface, viewport, direction, cx),
            )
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
                .filter_map(|child| element(child, surface, viewport, direction, cx)),
        );
    if node
        .children()
        .last()
        .is_some_and(|child| has_class(child, "badge-icon") && !has_class(child, "badge-overlay"))
    {
        let row = match direction {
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
    let top = nested_top_limit(contents, marker, &surface.utilities, viewport.dark)
        .map_or(top, |limit| top.min(limit));
    let layer = div().absolute();
    let layer = if marker.is_some_and(|child| has_class(child, "badge-overlay")) {
        layer.bottom_0()
    } else {
        layer.top(top)
    };
    let layer = match direction {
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
    utilities: &NativeStyleValues,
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
        px(6.)
    } else if has_class(marker, "badge-count") && badge_diameter(marker).is_some() {
        px(14.)
    } else {
        return None;
    };
    let height = match style::value(host, utilities, "height", dark) {
        Some(value) => style::points(value)?,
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
    utilities: &NativeStyleValues,
    viewport: style::Viewport,
) -> Stateful<Div> {
    let color = style::value(node, utilities, "border-color", viewport.dark)
        .and_then(|value| gpui::Rgba::try_from(value).ok())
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
                .size(px(6.))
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

pub(super) fn status_bar(
    view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    viewport: style::Viewport,
    direction: DesktopDirection,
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
    let render = |child| element(child, surface, viewport, direction, cx);
    let view = view.flex().items_center().min_w_0();
    let view = match direction {
        DesktopDirection::LeftToRight => view.flex_row(),
        DesktopDirection::RightToLeft => view.flex_row_reverse(),
    };
    let center = div().flex().flex_1().min_w_0().overflow_hidden();
    let center = if both {
        center.justify_center()
    } else if has_start == (direction == DesktopDirection::LeftToRight) {
        center.justify_end()
    } else {
        center.justify_start()
    };
    view.children(start.and_then(render))
        .child(center.children(children.first().and_then(render)))
        .children(end.and_then(render))
        .into_any_element()
}

pub(super) fn marker(
    view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    viewport: style::Viewport,
    direction: DesktopDirection,
    cx: &Context<Surface>,
) -> AnyElement {
    let center = has_class(node, "marker-center");
    let end = has_class(node, "marker-end");
    let separator = has_class(node, "marker-separator");
    let color = rgb(if viewport.dark {
        0x0057_6070
    } else {
        0x00ab_b6c7
    });
    let line = || div().flex_1().min_w_0().h(px(1.)).bg(color);
    let rtl = direction == DesktopDirection::RightToLeft;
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
    view.children((separator && (center || end)).then(line))
        .children(
            node.children()
                .iter()
                .filter_map(|child| element(child, surface, viewport, direction, cx)),
        )
        .children((separator && !end).then(line))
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

pub(super) fn spinner(view: Stateful<Div>, node: &DesktopNode, dark: bool) -> AnyElement {
    let extent = if has_class(node, "spinner-compact") {
        12.
    } else {
        16.
    };
    let color = rgb(if dark { 0x00ad_bdff } else { 0x0028_4d9c });
    let dots = [
        (0.5, 0.125),
        (0.765, 0.235),
        (0.875, 0.5),
        (0.765, 0.765),
        (0.5, 0.875),
        (0.235, 0.765),
        (0.125, 0.5),
        (0.235, 0.235),
    ];
    view.role(Role::Status)
        .aria_label(node.label().unwrap_or_default().to_owned())
        .relative()
        .size(px(extent))
        .flex_none()
        .with_animation(
            ("foundation-spinner", node.id() as usize),
            Animation::new(Duration::from_millis(800))
                .repeat()
                .with_steps(dots.len()),
            move |view, progress| {
                #[expect(
                    clippy::cast_precision_loss,
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "The animation progress is nonnegative and maps to a fixed set of dots"
                )]
                let phase = (progress * dots.len() as f32) as usize;
                let radius = extent / 8.;
                view.children(dots.into_iter().enumerate().map(|(index, (x, y))| {
                    let fade = (phase + dots.len() - index) % dots.len();
                    #[expect(
                        clippy::cast_precision_loss,
                        reason = "The fade index is bounded by the fixed dot count"
                    )]
                    let opacity = 1. - fade as f32 * 0.10;
                    div()
                        .absolute()
                        .left(px(x * extent - radius))
                        .top(px(y * extent - radius))
                        .size(px(radius * 2.))
                        .rounded_full()
                        .bg(color.alpha(opacity))
                }))
            },
        )
        .into_any_element()
}

pub(super) fn shimmer(
    view: Stateful<Div>,
    node: &DesktopNode,
    direction: DesktopDirection,
    dark: bool,
    utilities: &NativeStyleValues,
    reduced: bool,
) -> AnyElement {
    let view = view
        .relative()
        .min_w_0()
        .overflow_hidden()
        .child(node.text().unwrap_or_default().to_owned());
    if reduced || !has_class(node, "shimmer-running") {
        return view.into_any_element();
    }
    let prop = |key| style::value(node, utilities, key, dark);
    let reverse = (direction == DesktopDirection::RightToLeft)
        != (has_class(node, "shimmer-reverse") || prop("shimmer-direction") == Some("reverse"));
    let duration_ms = node
        .classes()
        .split_ascii_whitespace()
        .find_map(|token| token.strip_prefix("shimmer-duration-ms-")?.parse::<u64>().ok())
        .or_else(|| prop("shimmer-duration-ms").and_then(|s| s.parse::<u64>().ok()))
        .filter(|ms| *ms > 0)
        .unwrap_or(950);
    let spread_px = node
        .classes()
        .split_ascii_whitespace()
        .find_map(|token| token.strip_prefix("shimmer-spread-px-")?.parse::<f32>().ok())
        .or_else(|| prop("shimmer-spread-px").and_then(|s| s.parse::<f32>().ok()))
        .filter(|px| *px > 0.0);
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
        .or_else(|| prop("shimmer-spread").and_then(|s| s.parse::<f32>().ok()))
        .filter(|v| (0.0..=1.0).contains(v))
        .unwrap_or(0.3);
    let color = if has_class(node, "shimmer-color-primary") {
        rgb(if dark { 0x00fa_fafa } else { 0x0017_1717 })
    } else if has_class(node, "shimmer-color-success") {
        rgb(0x0022_c55e)
    } else {
        prop("shimmer-color")
            .and_then(|s| gpui::Rgba::try_from(s).ok())
            .unwrap_or_else(|| rgb(if dark { 0x0081_95d5 } else { 0x0077_99ea }))
    };
    let once = has_class(node, "shimmer-once");
    let generation = node
        .classes()
        .split_ascii_whitespace()
        .find_map(|token| token.strip_prefix("shimmer-gen-")?.parse::<usize>().ok())
        .unwrap_or(0);
    let mut anim = Animation::new(Duration::from_millis(duration_ms));
    if !once {
        anim = anim.repeat();
    }
    let band = div()
        .absolute()
        .top_0()
        .h_full()
        .bg(linear_gradient(
            90.,
            linear_color_stop(color.alpha(0.), 0.),
            linear_color_stop(color.alpha(0.45), 1.),
        ));
    let band = if let Some(half_px) = spread_px {
        band.w(px(half_px * 2.0))
    } else {
        band.w(relative(spread))
    };
    view.child(
        band.with_animation(
            ("foundation-shimmer", (node.id() as usize) ^ (generation << 20)),
            anim,
            move |sweep, progress| {
                let progress = if reverse { 1. - progress } else { progress };
                // Keep a sliver inside the clipped box at t = 0 so the sweep paints immediately.
                let progress = 0.01 + 0.98 * progress;
                if let Some(half_px) = spread_px {
                    sweep.left(relative(progress)).ml(px(-half_px))
                } else {
                    sweep.left(relative(progress * (1. + spread) - spread))
                }
            },
        ),
    )
    .into_any_element()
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
    if reduced || !has_class(node, "skeleton-pulse") {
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
