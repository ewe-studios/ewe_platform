//! Render hover groups, actions with children, and progress indicators.

use gpui::{
    canvas, div, fill, linear_color_stop, linear_gradient, point, px, AnyElement, Bounds, Context,
    Div, InteractiveElement, IntoElement, ParentElement, PathBuilder, Pixels, Rgba, Role,
    ScrollHandle, Stateful, StatefulInteractiveElement, Styled,
};

use super::{element, popup, style, ButtonFocusKey, DesktopNode, Surface};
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

pub(super) fn group<'a>(
    view: Stateful<Div>,
    node: &'a DesktopNode,
    surface: &'a Surface,
    scope: super::render_context::RenderScope<'a>,
    cx: &Context<Surface>,
) -> AnyElement {
    let id = node.id();
    let active = surface.hovered_group == Some(id);
    let view = if let Some(background) = style::value(
        node,
        &surface.utilities,
        "group-hover-background",
        scope.viewport.dark,
    )
    .filter(|_| active)
    .and_then(|value| Rgba::try_from(value).ok())
    {
        view.bg(background)
    } else {
        view
    };
    let child_scope = scope.enter(node, scope.direction);
    let trigger = view
        .on_hover(cx.listener(move |surface, entered: &bool, _, cx| {
            if *entered {
                surface.hovered_group = Some(id);
            } else if surface.hovered_group == Some(id) {
                surface.hovered_group = None;
            }
            cx.notify();
        }))
        .children(
            node.children()
                .iter()
                .filter(|child| {
                    !has_class(child, "hover-tooltip")
                        && (active || !has_class(child, "hover-only"))
                })
                .filter_map(|child| element(child, surface, child_scope, cx)),
        )
        .into_any_element();
    if !active {
        return trigger;
    }
    let tips = node
        .children()
        .iter()
        .filter(|child| has_class(child, "hover-tooltip"))
        .filter_map(|child| {
            element(child, surface, child_scope, cx).map(|tip| {
                popup::Placement::new(child, tip, None, std::rc::Rc::new(std::cell::Cell::new(None)))
            })
        })
        .collect();
    popup::attach(trigger, tips, scope.direction)
}

pub(super) fn ring(
    view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    dark: bool,
) -> AnyElement {
    let Some(percent) = node
        .value()
        .and_then(|s| s.parse::<f32>().ok())
        .filter(|v| (0.0..=100.0).contains(v))
    else {
        return view.into_any_element();
    };
    let color = style::value(node, &surface.utilities, "color", dark)
        .and_then(|s| Rgba::try_from(s).ok())
        .unwrap_or_else(|| gpui::rgb(0));
    let thickness = style::value(node, &surface.utilities, "stroke-width", dark)
        .and_then(style::points)
        .filter(|value| *value > px(0.));
    let mut view = view
        .role(Role::ProgressIndicator)
        .aria_value(percent.to_string());
    if let Some(label) = node.label() {
        view = view.aria_label(label.to_owned());
    }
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
                    if fraction == 0. {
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
    width: Pixels,
    color: Rgba,
) -> AnyElement {
    let overlay = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let offset = -handle.offset().x;
            let width = width.min(bounds.size.width / 2.);
            for (visible, left, angle) in [
                (offset > px(0.), bounds.left(), 90.),
                (offset < handle.max_offset().x, bounds.right() - width, 270.),
            ] {
                if visible {
                    let edge = Bounds::new(
                        point(left, bounds.top()),
                        gpui::size(width, bounds.size.height),
                    );
                    window.paint_quad(fill(
                        edge,
                        linear_gradient(
                            angle,
                            linear_color_stop(color, 0.),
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
    height: Pixels,
    color: Rgba,
) -> AnyElement {
    let overlay = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let max_y = handle.max_offset().y;
            let offset = -handle.offset().y;
            if max_y <= px(1.) || offset >= max_y - px(2.) {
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
                    linear_color_stop(color, 0.),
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
