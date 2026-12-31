//! Render a shared track and dispatch input to the named slider thumbs.

use std::{cell::Cell, rc::Rc};

use foundation_theme::compiled::{CompiledNativeTheme, KnownProp};
use foundation_ui::shared::slider::{
    SliderDrag, SliderKey, SliderRange, SliderScale, SliderSelection, SliderThumb,
};
use foundation_ui_wire::NodeKind;
use gpui::{
    canvas, div, fill, hsla, linear_color_stop, linear_gradient, point, px, relative, rgb, size,
    white, AccessibleAction, AnyElement, Bounds, BoxShadow, Context, Div, InteractiveElement,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement, Pixels, Point, Rgba, Role, Stateful, StatefulInteractiveElement, Styled, Window,
};

use super::{render_error, style, ButtonFocusKey, DesktopNode, Surface};

type TrackBounds = Rc<Cell<Option<Bounds<Pixels>>>>;

#[derive(Clone, Copy)]
enum HslaTrack {
    Hue,
    Saturation,
    Lightness,
    Alpha,
}

fn hsla_channel(node: &DesktopNode, prefix: &str, max: f32) -> Option<f32> {
    node.classes()
        .split_ascii_whitespace()
        .find_map(|class| class.strip_prefix(prefix)?.parse::<f32>().ok())
        .map(|value| (value / max).clamp(0.0, 1.0))
}

fn hsla_track_kind(node: &DesktopNode) -> Option<HslaTrack> {
    node.classes()
        .split_ascii_whitespace()
        .find_map(|class| match class {
            "picker-slider-hue" => Some(HslaTrack::Hue),
            "picker-slider-saturation" => Some(HslaTrack::Saturation),
            "picker-slider-lightness" => Some(HslaTrack::Lightness),
            "picker-slider-alpha" => Some(HslaTrack::Alpha),
            _ => None,
        })
}

/// Paint a 5px checkerboard behind the alpha channel gradient.
fn alpha_checkerboard(dark: bool) -> AnyElement {
    let light_cell = rgb(if dark { 0x0040_4040 } else { 0x00FF_FFFF });
    let dark_cell = rgb(if dark { 0x0026_2626 } else { 0x00D4_D4D4 });
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let cell = 5.0_f32;
            let width: f32 = bounds.size.width.into();
            let height: f32 = bounds.size.height.into();
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "Non-negative track dimensions convert cleanly to checkerboard tile counts"
            )]
            let cols = (width / cell).ceil().max(0.0) as u16;
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "Non-negative track dimensions convert cleanly to checkerboard tile counts"
            )]
            let rows = (height / cell).ceil().max(0.0) as u16;
            for row in 0..rows {
                for col in 0..cols {
                    let x_offset = f32::from(col) * cell;
                    let y_offset = f32::from(row) * cell;
                    let tile_w = (width - x_offset).min(cell).max(0.0);
                    let tile_h = (height - y_offset).min(cell).max(0.0);
                    let color = if (row + col) % 2 == 0 {
                        light_cell
                    } else {
                        dark_cell
                    };
                    window.paint_quad(fill(
                        Bounds::new(
                            point(
                                bounds.origin.x + px(x_offset),
                                bounds.origin.y + px(y_offset),
                            ),
                            size(px(tile_w), px(tile_h)),
                        ),
                        color,
                    ));
                }
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// Build the layered drop shadow for a color channel slider thumb.
fn hsla_thumb_shadow(dark: bool) -> Vec<BoxShadow> {
    let (key_alpha, ambient_alpha, ring_alpha) = if dark {
        (0.55, 0.35, 0.22)
    } else {
        (0.24, 0.14, 0.08)
    };
    vec![
        BoxShadow::new(px(0.), px(0.), hsla(0., 0., 0., ring_alpha))
            .blur_radius(px(0.))
            .spread_radius(px(1.)),
        BoxShadow::new(px(0.), px(1.), hsla(0., 0., 0., key_alpha))
            .blur_radius(px(3.))
            .spread_radius(px(0.)),
        BoxShadow::new(px(0.), px(1.), hsla(0., 0., 0., ambient_alpha))
            .blur_radius(px(1.))
            .spread_radius(px(0.)),
    ]
}

fn hsla_slider_track(
    view: Stateful<Div>,
    kind: HslaTrack,
    node: &DesktopNode,
    dark: bool,
) -> (Stateful<Div>, Div) {
    let h = hsla_channel(node, "picker-hsla-h-", 360.0).unwrap_or(0.0);
    let s = hsla_channel(node, "picker-hsla-s-", 100.0);
    let l = hsla_channel(node, "picker-hsla-l-", 100.0).unwrap_or(0.0);
    let bar = match kind {
        // Each 60-degree HSL sector is linear in sRGB, so six gradient segments
        // render a smooth spectrum with no discrete striping.
        HslaTrack::Hue => div()
            .flex()
            .flex_row()
            .size_full()
            .children((0u8..6).map(|sector| {
                let start = f32::from(sector) / 6.0;
                let end = f32::from((sector + 1) % 6) / 6.0;
                div().flex_1().h_full().bg(linear_gradient(
                    90.0,
                    linear_color_stop(hsla(start, 1.0, 0.5, 1.0), 0.0),
                    linear_color_stop(hsla(end, 1.0, 0.5, 1.0), 1.0),
                ))
            })),
        HslaTrack::Saturation => div().size_full().bg(linear_gradient(
            90.0,
            linear_color_stop(hsla(h, 0.0, l, 1.0), 0.0),
            linear_color_stop(hsla(h, 1.0, l, 1.0), 1.0),
        )),
        // Lightness is piecewise linear across 0..0.5 and 0.5..1.0 in sRGB.
        HslaTrack::Lightness => {
            let sat = s.unwrap_or(1.0);
            let mid = hsla(h, sat, 0.5, 1.0);
            div()
                .flex()
                .flex_row()
                .size_full()
                .child(div().flex_1().h_full().bg(linear_gradient(
                    90.0,
                    linear_color_stop(hsla(h, sat, 0.0, 1.0), 0.0),
                    linear_color_stop(mid, 1.0),
                )))
                .child(div().flex_1().h_full().bg(linear_gradient(
                    90.0,
                    linear_color_stop(mid, 0.0),
                    linear_color_stop(hsla(h, sat, 1.0, 1.0), 1.0),
                )))
        }
        HslaTrack::Alpha => {
            let sat = s.unwrap_or(0.0);
            div()
                .relative()
                .size_full()
                .child(alpha_checkerboard(dark))
                .child(div().absolute().inset_0().bg(linear_gradient(
                    90.0,
                    linear_color_stop(hsla(h, sat, l, 0.0), 0.0),
                    linear_color_stop(hsla(h, sat, l, 1.0), 1.0),
                )))
        }
    };
    let track_border = hsla(
        0.0,
        0.0,
        if dark { 1.0 } else { 0.0 },
        if dark { 0.16 } else { 0.12 },
    );
    let track = div()
        .relative()
        .w_full()
        .h(px(10.))
        .rounded_full()
        .overflow_hidden()
        .child(bar)
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded_full()
                .border_1()
                .border_color(track_border),
        );
    (view.relative().flex().items_center().flex_1().h_8(), track)
}

#[derive(Clone, Copy)]
struct SliderPalette {
    fill: Rgba,
    track: Rgba,
    thumb_bg: Rgba,
    thumb_border: Rgba,
}

fn slider_palette(
    node: &DesktopNode,
    utilities: &CompiledNativeTheme,
    dark: bool,
) -> SliderPalette {
    let neutral = node
        .classes()
        .split_ascii_whitespace()
        .any(|class| class == "kit-slider-neutral");
    let accent = style::color(node, utilities, KnownProp::AccentColor, dark);
    if neutral || accent.is_some() {
        let fill = accent.unwrap_or_else(|| rgb(if dark { 0x00FA_FAFA } else { 0x0017_1717 }));
        SliderPalette {
            fill,
            track: rgb(if dark { 0x0026_2626 } else { 0x00CB_CBCB }),
            thumb_bg: rgb(if dark { 0x000A_0A0A } else { 0x00FF_FFFF }),
            thumb_border: fill,
        }
    } else {
        let fill = rgb(0x0024_57C5);
        SliderPalette {
            fill,
            track: rgb(0x0081_90A8),
            thumb_bg: white().into(),
            thumb_border: fill,
        }
    }
}

fn slider_track(
    view: Stateful<Div>,
    vertical: bool,
    start: f32,
    end: f32,
    palette: SliderPalette,
) -> (Stateful<Div>, Div) {
    let fill = div().absolute().rounded_full().bg(palette.fill);
    let track = div().relative().rounded_full().bg(palette.track);
    let frame = view.relative().flex().items_center();
    let extent = relative((end - start).abs());
    let origin = relative(start.min(end));
    if vertical {
        (
            frame.w_7().h_32().justify_center(),
            track
                .w_2()
                .h_full()
                .child(fill.bottom(origin).h(extent).w_full()),
        )
    } else {
        (
            frame.w_full().h_7(),
            track
                .w_full()
                .h(px(6.0))
                .child(fill.left(origin).w(extent).h_full()),
        )
    }
}

pub(super) fn render(
    view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    viewport: style::Viewport,
    cx: &Context<Surface>,
) -> AnyElement {
    let scale = node.slider_scale();
    let Some(range) = node.slider_range().filter(|range| scale.is_valid(*range)) else {
        return render_error("Invalid slider range or scale").into_any_element();
    };
    let grouped = node.kind() == NodeKind::RANGE_SLIDER;
    let thumbs = if grouped {
        let [lower, upper] = node.children() else {
            return render_error("A slider range needs two endpoints").into_any_element();
        };
        [lower, upper].as_slice().to_vec()
    } else {
        vec![node]
    };
    let values: Vec<_> = thumbs
        .iter()
        .filter_map(|thumb| current_value(surface, thumb))
        .collect();
    let (first, last) = match values.as_slice() {
        [value] => (range.min(), *value),
        [lower, upper] if lower <= upper => (*lower, *upper),
        _ => return render_error("Invalid slider endpoint value").into_any_element(),
    };
    let bounds: TrackBounds = Rc::new(Cell::new(None));
    let measured = Rc::clone(&bounds);
    let measure = canvas(
        move |bounds, _, _| measured.set(Some(bounds)),
        |_, (), _, _| {},
    )
    .absolute()
    .size_full();
    #[expect(
        clippy::cast_possible_truncation,
        reason = "The normalized scale fraction is painted at GPUI pixel precision"
    )]
    let start = scale.position(range, first) as f32;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "The normalized scale fraction is painted at GPUI pixel precision"
    )]
    let end = scale.position(range, last) as f32;
    let vertical = is_vertical(node);
    let hsla_kind = (!vertical && !grouped)
        .then(|| hsla_track_kind(node))
        .flatten();
    let palette = slider_palette(node, &surface.utilities, viewport.dark);
    let (frame, track) = match hsla_kind {
        Some(kind) => hsla_slider_track(view, kind, node, viewport.dark),
        None => slider_track(view, vertical, start, end, palette),
    };
    let frame = style::apply(frame, node, &surface.utilities, viewport)
        .child(track)
        .child(measure);
    let mode = if grouped {
        ThumbMode::Grouped { palette }
    } else if hsla_kind.is_some() {
        ThumbMode::Hsla {
            dark: viewport.dark,
        }
    } else {
        ThumbMode::Standard { vertical, palette }
    };
    let frame = attach_thumbs(
        frame, node, &thumbs, &values, range, scale, end, mode, surface, cx,
    );
    let targets: Rc<[DesktopNode]> = thumbs.into_iter().cloned().collect();
    bind_pointer(frame, targets, bounds, range, scale, cx).into_any_element()
}

#[derive(Clone, Copy)]
enum ThumbMode {
    Grouped {
        palette: SliderPalette,
    },
    Hsla {
        dark: bool,
    },
    Standard {
        vertical: bool,
        palette: SliderPalette,
    },
}

#[expect(
    clippy::too_many_arguments,
    reason = "Thumb placement combines grouped range endpoints, HSLA styling, and slider axis"
)]
fn attach_thumbs(
    frame: Stateful<Div>,
    node: &DesktopNode,
    thumbs: &[&DesktopNode],
    values: &[u32],
    range: SliderRange,
    scale: SliderScale,
    end: f32,
    mode: ThumbMode,
    surface: &Surface,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    if let ThumbMode::Grouped { palette } = mode {
        return frame
            .role(Role::Group)
            .aria_label(node.label().unwrap_or_default().to_owned())
            .aria_disabled(!node.is_enabled())
            .children(thumbs.iter().zip(values.iter().copied()).map(|(thumb, value)| {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "The normalized thumb fraction is painted at GPUI pixel precision"
                )]
                let fraction = scale.position(range, value) as f32;
                let dot = div()
                    .size_4()
                    .rounded_full()
                    .border_1()
                    .border_color(palette.thumb_border)
                    .bg(palette.thumb_bg);
                let element = div()
                    .id(thumb.id() as usize)
                    .absolute()
                    .left(relative(fraction))
                    .ml(px(-8.0))
                    .h_full()
                    .flex()
                    .items_center()
                    .accessibility_id(thumb.name().unwrap_or_default().to_owned())
                    .child(dot);
                bind_thumb(element, thumb, value, scale, surface, cx)
            }));
    }
    let last = *values.last().unwrap_or(&range.min());
    if let ThumbMode::Hsla { dark } = mode {
        let thumb_bg = rgb(if dark { 0x00FA_FAFA } else { 0x00FF_FFFF });
        let thumb_border = hsla(0.0, 0.0, 0.0, if dark { 0.35 } else { 0.22 });
        let handle = div()
            .absolute()
            .size_4()
            .rounded_full()
            .border_1()
            .border_color(thumb_border)
            .bg(thumb_bg)
            .shadow(hsla_thumb_shadow(dark))
            .left(relative(end))
            .ml(px(-8.));
        return bind_thumb(frame.child(handle), node, last, scale, surface, cx);
    }
    let ThumbMode::Standard { vertical, palette } = mode else {
        unreachable!()
    };
    let handle = div()
        .absolute()
        .size_4()
        .rounded_full()
        .border_1()
        .border_color(palette.thumb_border)
        .bg(palette.thumb_bg);
    let handle = if vertical {
        handle.bottom(relative(end)).mb(px(-8.))
    } else {
        handle.left(relative(end)).ml(px(-8.))
    };
    bind_thumb(frame.child(handle), node, last, scale, surface, cx)
}

fn current_value(surface: &Surface, node: &DesktopNode) -> Option<u32> {
    let range = node.slider_range()?;
    let key = ButtonFocusKey::from(node);
    surface
        .slider_drag
        .as_ref()
        .filter(|(target, _)| *target == key)
        .and_then(|(_, drag)| drag.preview())
        .map(|value| range.snap(value))
        .or_else(|| node.slider_value())
}

fn bind_thumb(
    view: Stateful<Div>,
    node: &DesktopNode,
    preview: u32,
    scale: SliderScale,
    surface: &Surface,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    let Some((range, value)) = node.slider_range().zip(node.slider_value()) else {
        return view;
    };
    let mut thumb = view
        .role(Role::Slider)
        .aria_label(node.label().unwrap_or_default().to_owned())
        .aria_numeric_value(f64::from(preview))
        .aria_min_numeric_value(f64::from(range.min()))
        .aria_max_numeric_value(f64::from(range.max()))
        .aria_numeric_value_step(f64::from(range.step().get()))
        .aria_disabled(!node.is_enabled());
    if let Some(text) = node.text().filter(|_| value == preview) {
        thumb = thumb.aria_value(text.to_owned());
    }
    let Some(handle) = surface.button_focus.get(&ButtonFocusKey::from(node)) else {
        return thumb;
    };
    let key_node = node.clone();
    thumb = thumb
        .focusable()
        .track_focus(handle)
        .on_key_down(
            cx.listener(move |surface, event: &KeyDownEvent, window, cx| {
                let key = match (event.keystroke.key.as_str(), scale.is_reversed()) {
                    ("left", false) | ("right", true) | ("down", _) => SliderKey::Decrease,
                    ("right", false) | ("left", true) | ("up", _) => SliderKey::Increase,
                    ("home", _) => SliderKey::Home,
                    ("end", _) => SliderKey::End,
                    _ => return,
                };
                if let Some(requested) = range.key_value(value, key) {
                    dispatch(surface, &key_node, requested, window, cx);
                }
                cx.stop_propagation();
            }),
        );
    for (action, increase) in [
        (AccessibleAction::Increment, true),
        (AccessibleAction::Decrement, false),
    ] {
        let node = node.clone();
        let surface = cx.entity().downgrade();
        thumb = thumb.on_a11y_action(action, move |_, window, cx| {
            if let Some(surface) = surface.upgrade() {
                surface.update(cx, |surface, cx| {
                    dispatch(surface, &node, range.advance(value, increase), window, cx);
                });
            }
        });
    }
    thumb
}

fn bind_pointer(
    frame: Stateful<Div>,
    targets: Rc<[DesktopNode]>,
    bounds: TrackBounds,
    range: SliderRange,
    scale: SliderScale,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    let vertical = targets.first().is_some_and(is_vertical);
    let start_targets = Rc::clone(&targets);
    let move_targets = Rc::clone(&targets);
    let release_targets = Rc::clone(&targets);
    let start_bounds = Rc::clone(&bounds);
    let move_bounds = Rc::clone(&bounds);
    let release_bounds = Rc::clone(&bounds);
    frame
        .cursor_pointer()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |surface, event: &MouseDownEvent, window, cx| {
                let Some(fraction) = fraction_at(start_bounds.get(), event.position, vertical)
                else {
                    return;
                };
                let Some(target) = nearest(&start_targets, range, scale, fraction).cloned() else {
                    return;
                };
                let is_hsla = hsla_track_kind(&target).is_some();
                if surface.pending && !is_hsla {
                    return;
                }
                let Some(value) = target.slider_value() else {
                    return;
                };
                if target.change_action().is_some() {
                    let mut drag = SliderDrag::begin_scaled(range, scale, value, fraction);
                    let key = ButtonFocusKey::from(&target);
                    if is_hsla {
                        if let Some(requested) = drag.preview().filter(|&v| v != value) {
                            drag.set_committed(requested);
                            if surface.pending {
                                if let Some(name) = target.name() {
                                    surface.pending_live_change =
                                        Some((name.to_owned(), requested.to_string()));
                                }
                            } else {
                                dispatch(surface, &target, requested, window, cx);
                            }
                        }
                    }
                    surface.slider_drag = Some((key, drag));
                    surface.focus_node(target.id(), window, cx);
                    cx.notify();
                }
            }),
        )
        .on_mouse_move(
            cx.listener(move |surface, event: &MouseMoveEvent, window, cx| {
                let live_update = {
                    if let Some((key, drag)) = surface.slider_drag.as_mut() {
                        if event.dragging() && active_thumb(&move_targets, key).is_some() {
                            if let Some(fraction) =
                                fraction_at(move_bounds.get(), event.position, vertical)
                            {
                                let before = drag.preview();
                                if drag.move_to(fraction) != before {
                                    let requested = drag.preview();
                                    let target = active_thumb(&move_targets, key).cloned();
                                    if let (Some(target), Some(requested)) = (target, requested) {
                                        if hsla_track_kind(&target).is_some() {
                                            drag.set_committed(requested);
                                            Some((target, requested))
                                        } else {
                                            None
                                        }
                                    } else {
                                        None
                                    }
                                } else {
                                    None
                                }
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                };
                if let Some((target, requested)) = live_update {
                    if surface.pending {
                        if let Some(name) = target.name() {
                            surface.pending_live_change =
                                Some((name.to_owned(), requested.to_string()));
                        }
                    } else {
                        dispatch(surface, &target, requested, window, cx);
                    }
                    cx.notify();
                } else if surface.slider_drag.is_some() && event.dragging() {
                    cx.notify();
                }
            }),
        )
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(move |surface, event: &MouseUpEvent, window, cx| {
                release(
                    surface,
                    &release_targets,
                    fraction_at(release_bounds.get(), event.position, vertical),
                    window,
                    cx,
                );
            }),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(move |surface, event: &MouseUpEvent, window, cx| {
                release(
                    surface,
                    &targets,
                    fraction_at(bounds.get(), event.position, vertical),
                    window,
                    cx,
                );
            }),
        )
}

fn nearest(
    nodes: &[DesktopNode],
    range: SliderRange,
    scale: SliderScale,
    fraction: f64,
) -> Option<&DesktopNode> {
    match nodes {
        [single] => Some(single),
        [lower, upper] => {
            if lower.change_action().is_none() {
                return Some(upper);
            }
            if upper.change_action().is_none() {
                return Some(lower);
            }
            let selection =
                SliderSelection::new(range, lower.slider_value()?, upper.slider_value()?)?;
            match selection.nearest_thumb(range, scale, fraction) {
                SliderThumb::Lower => Some(lower),
                SliderThumb::Upper => Some(upper),
            }
        }
        _ => None,
    }
}

fn active_thumb<'a>(nodes: &'a [DesktopNode], key: &ButtonFocusKey) -> Option<&'a DesktopNode> {
    nodes
        .iter()
        .find(|node| ButtonFocusKey::from(*node) == *key)
}

fn is_vertical(node: &DesktopNode) -> bool {
    node.classes()
        .split_ascii_whitespace()
        .any(|class| class == "slider-vertical")
}

fn fraction_at(
    bounds: Option<Bounds<Pixels>>,
    position: Point<Pixels>,
    vertical: bool,
) -> Option<f64> {
    let bounds = bounds?;
    if vertical {
        let height: f32 = bounds.size.height.into();
        let offset: f32 = (bounds.bottom() - position.y).into();
        return (height > 0.0).then(|| f64::from(offset / height));
    }
    let width: f32 = bounds.size.width.into();
    let offset: f32 = (position.x - bounds.origin.x).into();
    (width > 0.0).then(|| f64::from(offset / width))
}

fn release(
    surface: &mut Surface,
    nodes: &[DesktopNode],
    fraction: Option<f64>,
    window: &mut Window,
    cx: &mut Context<Surface>,
) {
    let Some(target) = surface
        .slider_drag
        .as_ref()
        .and_then(|(key, _)| active_thumb(nodes, key))
        .cloned()
    else {
        return;
    };
    if let Some((_, mut drag)) = surface.slider_drag.take() {
        if let Some(requested) = fraction.and_then(|position| drag.release(position)) {
            if surface.pending && hsla_track_kind(&target).is_some() {
                if let Some(name) = target.name() {
                    surface.pending_live_change = Some((name.to_owned(), requested.to_string()));
                }
            } else {
                dispatch(surface, &target, requested, window, cx);
            }
        }
        cx.notify();
    }
}

fn dispatch(
    surface: &mut Surface,
    node: &DesktopNode,
    requested: u32,
    window: &mut Window,
    cx: &mut Context<Surface>,
) {
    if let Some((action, event)) = node.slider_action(requested) {
        surface.activate(action.to_owned(), event, window, cx);
    }
}
