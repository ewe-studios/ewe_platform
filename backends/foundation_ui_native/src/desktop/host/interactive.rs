//! Render hover groups, actions with children, and progress indicators.

use std::{rc::Rc, time::Duration};

use foundation_theme::compiled::KnownProp;
use gpui::{
    Animation, AnimationExt, AnyElement, Bounds, Context, Div, InteractiveElement, IntoElement,
    ParentElement, PathBuilder, Pixels, Rgba, Role, ScrollHandle, Stateful,
    StatefulInteractiveElement, Styled, canvas, div, fill, linear_color_stop, linear_gradient,
    point, px,
};

use super::{
    ButtonFocusKey, DesktopNode, Surface, element,
    motion::{Easing, MotionRuntime},
    popup, style,
};
use crate::desktop::keyboard::has_class;

pub(super) fn pressable(
    mut view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    if let Some(focus) = surface.button_focus.get(&ButtonFocusKey::from(node)) {
        view = view.track_focus(focus);
    }
    let Some((action, event)) = node.tap_action() else {
        return view;
    };
    let action = action.to_owned();
    let click = (action.clone(), event.clone());
    view.role(Role::Button)
        .cursor_pointer()
        .focusable()
        .on_click(cx.listener(move |surface, _, window, cx| {
            surface.activate(click.0.clone(), click.1.clone(), window, cx);
            cx.stop_propagation();
        }))
        .on_key_down(
            cx.listener(move |surface, key: &gpui::KeyDownEvent, window, cx| {
                if !key.is_held && matches!(key.keystroke.key.as_str(), "enter" | "space") {
                    surface.activate(action.clone(), event.clone(), window, cx);
                    cx.stop_propagation();
                }
            }),
        )
}

pub(super) fn shown(parent: &DesktopNode, child: &DesktopNode, hovered: Option<u32>) -> bool {
    hovered == Some(parent.id())
        || !has_class(parent, "hover-group")
        || !(has_class(child, "hover-only") || has_class(child, "hover-tooltip"))
}

fn has_existing_hover(node: &DesktopNode, surface: &Surface, dark: bool) -> bool {
    let overlay_trigger = node.name().is_some_and(|anchor| {
        surface
            .popups
            .get(anchor)
            .into_iter()
            .flatten()
            .filter_map(|id| super::find_node_id(surface.view.root(), *id))
            .any(super::overlay_input::is_local)
    });
    let swatch_hover = (has_class(node, "preview-on-hover")
        && super::color_input::tap(node, dark).is_some())
        || node.classes().split_ascii_whitespace().any(|class| {
            class
                .strip_prefix(foundation_ui::components::fields::COLOR_SWATCH_PREFIX)
                .and_then(foundation_ui::components::fields::RgbColor::parse)
                .is_some()
        });
    overlay_trigger || swatch_hover
}

pub(super) fn group<'a>(
    view: Stateful<Div>,
    node: &'a DesktopNode,
    surface: &'a Surface,
    scope: super::render_context::RenderScope<'a>,
    cx: &Context<Surface>,
) -> AnyElement {
    let id = node.id();
    let active = surface.hovered_group == Some(id);
    let view = if let Some(background) = active
        .then(|| {
            style::color(
                node,
                &surface.utilities,
                KnownProp::GroupHoverBackground,
                scope.viewport.dark,
            )
        })
        .flatten()
    {
        view.bg(background)
    } else {
        view
    };
    let hover_handler = cx.listener(move |surface, entered: &bool, _, cx| {
        if *entered {
            surface.hovered_group = Some(id);
        } else if surface.hovered_group == Some(id) {
            surface.hovered_group = None;
        }
        cx.notify();
    });
    let child_scope = scope.enter(node, scope.direction);
    let children = node
        .children()
        .iter()
        .filter(|child| {
            !has_class(child, "hover-tooltip") && (active || !has_class(child, "hover-only"))
        })
        .filter_map(|child| element(child, surface, child_scope, cx));
    let trigger = if has_existing_hover(node, surface, scope.viewport.dark) {
        // Attach the group listener to an overlay child when the shell already owns on_hover.
        let mut container = view;
        if container.interactivity().base_style.position.is_none() {
            container = container.relative();
        }
        let sensor = div()
            .id(("hover-group", id as usize))
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .on_hover(hover_handler);
        container
            .children(children)
            .child(sensor)
            .into_any_element()
    } else {
        view.on_hover(hover_handler)
            .children(children)
            .into_any_element()
    };
    if !active {
        return trigger;
    }
    let tips = node
        .children()
        .iter()
        .filter(|child| has_class(child, "hover-tooltip"))
        .filter_map(|child| {
            let tip_key = format!(
                "hover-tooltip:{}",
                child
                    .name()
                    .map_or_else(|| child.id().to_string(), str::to_owned)
            );
            let progress = surface.motion.enter_progress(
                tip_key,
                Duration::from_millis(150),
                Easing::EaseOutCubic,
            );
            element(child, surface, child_scope, cx).map(|tip| {
                let animated = div()
                    .relative()
                    .top(px(4.0 * (1.0 - progress)))
                    .opacity(progress)
                    .child(tip)
                    .into_any_element();
                popup::Placement::new(
                    child,
                    animated,
                    None,
                    std::rc::Rc::new(std::cell::Cell::new(None)),
                )
            })
        })
        .collect();
    popup::attach(trigger, tips, scope.direction)
}

fn ring_indeterminate(
    view: Stateful<Div>,
    node: &DesktopNode,
    color: Rgba,
    thickness: Option<Pixels>,
    reduced: bool,
) -> AnyElement {
    let paint_arc = move |start_angle: f32| {
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let diameter = bounds.size.width.min(bounds.size.height);
                let stroke = thickness.unwrap_or(diameter * 0.15);
                let radius = (diameter - stroke) / 2.;
                if radius <= px(0.) {
                    return;
                }
                let at = |angle: f32| {
                    bounds.center() + point(radius * angle.sin(), -radius * angle.cos())
                };
                let mut track = PathBuilder::stroke(stroke);
                track.move_to(at(0.));
                for half in [1., 2.] {
                    track.arc_to(
                        point(radius, radius),
                        px(0.),
                        false,
                        true,
                        at(std::f32::consts::PI * half),
                    );
                }
                if let Ok(path) = track.build() {
                    window.paint_path(path, color.alpha(0.2));
                }
                let sweep = std::f32::consts::FRAC_PI_2 * 1.4;
                let mut arc = PathBuilder::stroke(stroke);
                arc.move_to(at(start_angle));
                arc.arc_to(
                    point(radius, radius),
                    px(0.),
                    false,
                    true,
                    at(start_angle + sweep),
                );
                if let Ok(path) = arc.build() {
                    window.paint_path(path, color);
                }
            },
        )
        .size_full()
    };
    if reduced || has_class(node, "static-preview") {
        return view.child(paint_arc(0.0)).into_any_element();
    }
    view.with_animation(
        ("progress-ring-indeterminate", node.id() as usize),
        Animation::new(Duration::from_millis(1000)).repeat(),
        move |container, progress| container.child(paint_arc(progress * std::f32::consts::TAU)),
    )
    .into_any_element()
}

pub(super) fn ring(
    view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    dark: bool,
) -> AnyElement {
    let target_percent = node
        .value()
        .and_then(|s| s.parse::<f32>().ok())
        .filter(|v| (0.0..=100.0).contains(v));
    let indeterminate = has_class(node, "progress-indeterminate") || target_percent.is_none();
    let color = style::color(node, &surface.utilities, KnownProp::Color, dark)
        .unwrap_or_else(|| gpui::rgb(0));
    let thickness = style::custom_points(node, &surface.utilities, "stroke-width", dark)
        .filter(|value| *value > px(0.));
    let mut view = view.role(Role::ProgressIndicator);
    if let Some(percent) = target_percent {
        view = view.aria_value(percent.to_string());
    }
    if let Some(label) = node.label() {
        view = view.aria_label(label.to_owned());
    }
    if indeterminate {
        return ring_indeterminate(view, node, color, thickness, surface.motion.reduce_motion());
    }

    let tokens = surface.motion.tokens();
    let key = format!(
        "progress-ring:{}",
        node.name()
            .map_or_else(|| node.id().to_string(), str::to_owned)
    );
    let percent = surface.motion.transition(
        key,
        target_percent.unwrap_or(0.0),
        tokens.duration_normal,
        tokens.easing_move,
    );
    view.child(
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let diameter = bounds.size.width.min(bounds.size.height);
                let stroke = thickness.unwrap_or(diameter * 0.15);
                let radius = (diameter - stroke) / 2.;
                if radius <= px(0.) {
                    return;
                }
                for (fraction, tint) in [(1., color.alpha(0.2)), (percent / 100., color)] {
                    if fraction <= 0. {
                        continue;
                    }
                    let mut path = PathBuilder::stroke(stroke);
                    let at = |angle: f32| {
                        bounds.center() + point(radius * angle.sin(), -radius * angle.cos())
                    };
                    path.move_to(at(0.));
                    for half in [1., 2.] {
                        path.arc_to(
                            point(radius, radius),
                            px(0.),
                            false,
                            true,
                            at(fraction * std::f32::consts::PI * half),
                        );
                    }
                    match path.build() {
                        Ok(path) => window.paint_path(path, tint),
                        Err(error) => tracing::warn!(%error,"Cannot paint progress arc"),
                    }
                }
            },
        )
        .size_full(),
    )
    .into_any_element()
}

pub(super) fn fade(
    scroll: AnyElement,
    handle: ScrollHandle,
    key: String,
    width: Pixels,
    color: Rgba,
    motion: Rc<MotionRuntime>,
) -> AnyElement {
    let overlay = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let offset = -handle.offset().x;
            let width = width.min(bounds.size.width / 2.);
            let start_alpha = motion.transition(
                format!("scroll-fade-start:{key}"),
                f32::from(offset > px(0.)),
                Duration::from_millis(200),
                Easing::EaseOutCubic,
            );
            let end_alpha = motion.transition(
                format!("scroll-fade-end:{key}"),
                f32::from(offset < handle.max_offset().x),
                Duration::from_millis(200),
                Easing::EaseOutCubic,
            );
            for (alpha, left, angle) in [
                (start_alpha, bounds.left(), 90.),
                (end_alpha, bounds.right() - width, 270.),
            ] {
                if alpha > 0.001 {
                    let edge = Bounds::new(
                        point(left, bounds.top()),
                        gpui::size(width, bounds.size.height),
                    );
                    window.paint_quad(fill(
                        edge,
                        linear_gradient(
                            angle,
                            linear_color_stop(color.alpha(color.a * alpha), 0.),
                            linear_color_stop(color.alpha(0.), 1.),
                        ),
                    ));
                }
            }
        },
    )
    .absolute()
    .size_full();
    div()
        .relative()
        .flex()
        .flex_col()
        .min_w_0()
        .w_full()
        .child(scroll)
        .child(overlay)
        .into_any_element()
}

pub(super) fn fade_vertical(
    scroll: AnyElement,
    handle: ScrollHandle,
    key: String,
    height: Pixels,
    color: Rgba,
    motion: Rc<MotionRuntime>,
) -> AnyElement {
    let overlay = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let max_y = handle.max_offset().y;
            let offset = -handle.offset().y;
            let visible = max_y > px(1.) && offset < max_y - px(2.);
            let alpha = motion.transition(
                format!("scroll-fade-bottom:{key}"),
                f32::from(visible),
                Duration::from_millis(200),
                Easing::EaseOutCubic,
            );
            if alpha <= 0.001 {
                return;
            }
            let band = height.min(bounds.size.height / 2.);
            let edge = Bounds::new(
                point(bounds.left(), bounds.bottom() - band),
                gpui::size(bounds.size.width, band),
            );
            window.paint_quad(fill(
                edge,
                linear_gradient(
                    0.,
                    linear_color_stop(color.alpha(color.a * alpha), 0.),
                    linear_color_stop(color.alpha(0.), 1.),
                ),
            ));
        },
    )
    .absolute()
    .size_full();
    div()
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .min_w_0()
        .w_full()
        .child(scroll)
        .child(overlay)
        .into_any_element()
}
