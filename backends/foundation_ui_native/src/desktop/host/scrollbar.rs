//! Draw and control scroll thumbs from the measured desktop viewport.

use foundation_ui::shared::rows::{
    SCROLLBAR_AUTO_HIDE_CLASS, SCROLLBAR_BOTH_CLASS, SCROLLBAR_HORIZONTAL_CLASS,
    SCROLLBAR_LEFT_CLASS, SCROLLBAR_TOP_CLASS, SCROLLBAR_VERTICAL_CLASS,
};
use gpui::{
    canvas, div, fill, point, px, size, AnyElement, Bounds, Context, DispatchPhase,
    InteractiveElement, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, Point, Role, ScrollHandle, StatefulInteractiveElement,
    Styled,
};

use super::{viewport::ScrollKey, ButtonFocusKey, DesktopNode, Surface};
use crate::desktop::keyboard::has_class;

const TRACK_WIDTH: f32 = 14.0;
const TRACK_PADDING: f32 = 2.0;
const MIN_THUMB_LENGTH: f32 = 18.0;

#[derive(Clone, Copy)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Each axis has a separate enable flag and independent placement"
)]
pub(super) struct Axes {
    pub(super) horizontal: bool,
    pub(super) vertical: bool,
    top: bool,
    left: bool,
}

pub(super) fn axes(node: &DesktopNode) -> Option<Axes> {
    let both = has_class(node, SCROLLBAR_BOTH_CLASS);
    let horizontal = both || has_class(node, SCROLLBAR_HORIZONTAL_CLASS);
    let vertical = both || has_class(node, SCROLLBAR_VERTICAL_CLASS);
    (horizontal || vertical).then_some(Axes {
        horizontal,
        vertical,
        top: has_class(node, SCROLLBAR_TOP_CLASS),
        left: has_class(node, SCROLLBAR_LEFT_CLASS),
    })
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Axis {
    Horizontal,
    Vertical,
}

impl Axis {
    fn coordinate(self, point: Point<Pixels>) -> Pixels {
        match self {
            Self::Horizontal => point.x,
            Self::Vertical => point.y,
        }
    }

    fn update_offset(self, handle: &ScrollHandle, value: Pixels) {
        let mut offset = handle.offset();
        match self {
            Self::Horizontal => offset.x = value.clamp(-handle.max_offset().x, px(0.0)),
            Self::Vertical => offset.y = value.clamp(-handle.max_offset().y, px(0.0)),
        }
        handle.set_offset(offset);
    }
}

#[derive(Clone, Copy)]
struct Geometry {
    axis: Axis,
    track: Bounds<Pixels>,
    thumb: Bounds<Pixels>,
    travel: Pixels,
    maximum: Pixels,
}

pub(super) struct Drag {
    key: ScrollKey,
    axis: Axis,
    origin: Pixels,
    offset: Pixels,
}

fn geometry(
    handle: &ScrollHandle,
    viewport: Bounds<Pixels>,
    axis: Axis,
    placement: Axes,
    corner: Pixels,
) -> Option<Geometry> {
    let maximum = axis.coordinate(handle.max_offset());
    let length = match axis {
        Axis::Horizontal => viewport.size.width,
        Axis::Vertical => viewport.size.height,
    };
    let track_length = length - px(2.0 * TRACK_PADDING) - corner;
    if maximum <= px(0.0) || track_length <= px(0.0) {
        return None;
    }
    let thumb_length = (track_length * (length / (length + maximum)))
        .max(px(MIN_THUMB_LENGTH))
        .min(track_length);
    let travel = track_length - thumb_length;
    let fraction = (-axis.coordinate(handle.offset()) / maximum).clamp(0.0, 1.0);
    let displacement = travel * fraction;
    let cross = px(TRACK_WIDTH - TRACK_PADDING);
    let (track, thumb) = match axis {
        Axis::Horizontal => {
            let before = if placement.left { corner } else { px(0.0) };
            let y = if placement.top {
                viewport.top() + px(TRACK_PADDING)
            } else {
                viewport.bottom() - px(TRACK_WIDTH)
            };
            let start = point(viewport.left() + px(TRACK_PADDING) + before, y);
            (
                Bounds::new(start, size(track_length, cross)),
                Bounds::new(
                    start + point(displacement, px(0.0)),
                    size(thumb_length, cross),
                ),
            )
        }
        Axis::Vertical => {
            let before = if placement.top { corner } else { px(0.0) };
            let x = if placement.left {
                viewport.left() + px(TRACK_PADDING)
            } else {
                viewport.right() - px(TRACK_WIDTH)
            };
            let start = point(x, viewport.top() + px(TRACK_PADDING) + before);
            (
                Bounds::new(start, size(cross, track_length)),
                Bounds::new(
                    start + point(px(0.0), displacement),
                    size(cross, thumb_length),
                ),
            )
        }
    };
    Some(Geometry {
        axis,
        track,
        thumb,
        travel,
        maximum,
    })
}

fn drag_offset(geometry: Geometry, drag: &Drag, at: Point<Pixels>) -> Pixels {
    if geometry.travel <= px(0.0) {
        return drag.offset;
    }
    let shift = geometry.axis.coordinate(at) - drag.origin;
    drag.offset - geometry.maximum * (shift / geometry.travel)
}

#[expect(
    clippy::too_many_lines,
    reason = "Scrollbar attachment keeps pointer handlers and their shared drag state at one entry point"
)]
pub(super) fn attach(
    content: AnyElement,
    axes: Axes,
    handle: ScrollHandle,
    key: ScrollKey,
    node: &DesktopNode,
    surface: &Surface,
    cx: &Context<Surface>,
) -> AnyElement {
    let id = node.id();
    let paired = has_class(
        node,
        foundation_ui::components::editor_diff::PAIRED_SCROLLBARS_CLASS,
    );
    let auto_hide = has_class(node, SCROLLBAR_AUTO_HIDE_CLASS);
    let show_bars = !auto_hide
        || surface.scrollbar_revealed.contains(&key)
        || surface
            .scrollbar_drag
            .as_ref()
            .is_some_and(|drag| drag.key == key);
    let measure = handle.clone();
    let weak = cx.entity().downgrade();
    let paint_key = key.clone();
    let paint = canvas(
        move |bounds, _, _| {
            if !show_bars {
                return [None, None, None];
            }
            let extent = measure.max_offset();
            let corner =
                if axes.horizontal && axes.vertical && extent.x > px(0.0) && extent.y > px(0.0) {
                    px(TRACK_WIDTH)
                } else {
                    px(0.0)
                };
            // Each comparison pane has its own thumb. Both move the same rows.
            let mut first = bounds;
            if paired {
                first.size.width = bounds.size.width / 2.;
            }
            [
                axes.horizontal
                    .then(|| geometry(&measure, bounds, Axis::Horizontal, axes, corner))
                    .flatten(),
                axes.vertical
                    .then(|| geometry(&measure, first, Axis::Vertical, axes, corner))
                    .flatten(),
                paired
                    .then(|| {
                        geometry(
                            &measure,
                            bounds,
                            Axis::Vertical,
                            Axes {
                                left: false,
                                ..axes
                            },
                            corner,
                        )
                    })
                    .flatten(),
            ]
        },
        move |_, bars, window, _| {
            for bar in bars.into_iter().flatten() {
                window.paint_quad(fill(bar.track, gpui::rgba(0x8190_A85C)));
                window.paint_quad(fill(bar.thumb, gpui::rgb(0x0052_6781)));
                let press = weak.clone();
                let movement = weak.clone();
                let release = weak.clone();
                let start_handle = handle.clone();
                let move_handle = handle.clone();
                let up_handle = handle.clone();
                let mut hit = bar.thumb;
                if paired {
                    hit.origin.x -= px(TRACK_PADDING);
                    hit.size.width += px(2. * TRACK_PADDING);
                }
                let start_key = paint_key.clone();
                let move_key = paint_key.clone();
                let up_key = paint_key.clone();
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    if phase != DispatchPhase::Capture
                        || event.button != MouseButton::Left
                        || !hit.contains(&event.position)
                    {
                        return;
                    }
                    if let Some(surface) = press.upgrade() {
                        surface.update(cx, |surface, cx| {
                            if !surface.is_mounted() || !surface.modal_focus.allows(id) {
                                return;
                            }
                            surface.divider_drag = None;
                            surface.scrollbar_drag = Some(Drag {
                                key: start_key.clone(),
                                axis: bar.axis,
                                origin: bar.axis.coordinate(event.position),
                                offset: bar.axis.coordinate(start_handle.offset()),
                            });
                            surface.focus_node(id, window, cx);
                            cx.stop_propagation();
                        });
                    }
                });
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                    if phase != DispatchPhase::Capture || !event.dragging() {
                        return;
                    }
                    if let Some(surface) = movement.upgrade() {
                        surface.update(cx, |surface, cx| {
                            if let Some(drag) = surface
                                .scrollbar_drag
                                .as_ref()
                                .filter(|drag| drag.key == move_key && drag.axis == bar.axis)
                            {
                                bar.axis.update_offset(
                                    &move_handle,
                                    drag_offset(bar, drag, event.position),
                                );
                                cx.notify();
                                cx.stop_propagation();
                            }
                        });
                    }
                });
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                    if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                        return;
                    }
                    if let Some(surface) = release.upgrade() {
                        surface.update(cx, |surface, cx| {
                            let active = surface
                                .scrollbar_drag
                                .as_ref()
                                .is_some_and(|drag| drag.key == up_key && drag.axis == bar.axis);
                            if active {
                                if let Some(drag) = surface.scrollbar_drag.take() {
                                    bar.axis.update_offset(
                                        &up_handle,
                                        drag_offset(bar, &drag, event.position),
                                    );
                                    cx.notify();
                                    cx.stop_propagation();
                                }
                            }
                        });
                    }
                });
            }
        },
    )
    .absolute()
    .size_full();
    let mut frame = div()
        .id(("foundation-scrollbar", id as usize))
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .min_w_0()
        .role(Role::ScrollView)
        .child(content)
        .child(paint);
    if auto_hide {
        let hover_key = key.clone();
        let scroll_key = key.clone();
        frame = frame
            .on_hover(cx.listener(move |surface, entered: &bool, _, cx| {
                let changed = if *entered {
                    surface.scrollbar_revealed.insert(hover_key.clone())
                } else {
                    surface.scrollbar_revealed.remove(&hover_key)
                };
                if changed {
                    cx.notify();
                }
            }))
            .on_scroll(cx.listener(move |surface, _, _, cx| {
                if surface.scrollbar_revealed.insert(scroll_key.clone()) {
                    cx.notify();
                }
            }));
    }
    if let Some(name) = node.name() {
        frame = frame.accessibility_id(name.to_owned());
    }
    if let Some(label) = node.label() {
        frame = frame.aria_label(label.to_owned());
    }
    if let Some(focus) = surface.button_focus.get(&ButtonFocusKey::from(node)) {
        let focus = focus.clone();
        let list_viewport = has_class(node, foundation_ui::shared::rows::LIST_VIEWPORT_CLASS);
        frame = frame.track_focus(&focus).on_key_down(cx.listener(
            move |surface, event: &KeyDownEvent, window, cx| {
                if !focus.is_focused(window) {
                    return;
                }
                if list_viewport {
                    let stroke = &event.keystroke;
                    let cmd = match stroke.key.as_str() {
                        "up" if stroke.modifiers.number_of_modifiers() == 0 => Some("key:up"),
                        "down" if stroke.modifiers.number_of_modifiers() == 0 => Some("key:down"),
                        "escape" if stroke.modifiers.number_of_modifiers() == 0 => Some("key:escape"),
                        "enter"
                            if stroke.modifiers.number_of_modifiers() == 0
                                || (stroke.modifiers.number_of_modifiers() == 1
                                    && (stroke.modifiers.platform || stroke.modifiers.control)) =>
                        {
                            Some("key:confirm")
                        }
                        _ => None,
                    };
                    if let Some(cmd) = cmd {
                        if let Some((action, mut input)) = super::find_node_id(surface.view.root(), id)
                            .and_then(first_list_record_action)
                        {
                            cmd.clone_into(&mut input.value);
                            surface.activate(action.to_owned(), input, window, cx);
                            cx.stop_propagation();
                            return;
                        }
                    }
                }
                if event.keystroke.modifiers.modified() {
                    return;
                }
                if let Some(handle) = surface.scroll_handles.get(&key) {
                    if scroll_by_key(handle, axes, &event.keystroke.key) {
                        cx.notify();
                        cx.stop_propagation();
                    }
                }
            },
        ));
    }
    frame.into_any_element()
}

fn first_list_record_action(node: &DesktopNode) -> Option<(&str, crate::EventInput)> {
    if node.is_hidden() {
        return None;
    }
    if has_class(node, foundation_ui::shared::rows::LIST_RECORD_CLASS) && node.is_enabled() {
        return node.tap_action();
    }
    for child in node.children() {
        if let Some(found) = first_list_record_action(child) {
            return Some(found);
        }
    }
    None
}

fn scroll_by_key(handle: &ScrollHandle, axes: Axes, key: &str) -> bool {
    let offset = handle.offset();
    let max = handle.max_offset();
    let viewport = handle.bounds().size;
    match key {
        "home" | "end" => {
            let end = key == "end";
            if axes.horizontal {
                Axis::Horizontal.update_offset(handle, if end { -max.x } else { px(0.0) });
            }
            if axes.vertical {
                Axis::Vertical.update_offset(handle, if end { -max.y } else { px(0.0) });
            }
        }
        "left" if axes.horizontal => Axis::Horizontal.update_offset(handle, offset.x + px(24.0)),
        "right" if axes.horizontal => Axis::Horizontal.update_offset(handle, offset.x - px(24.0)),
        "up" if axes.vertical => Axis::Vertical.update_offset(handle, offset.y + px(24.0)),
        "down" if axes.vertical => Axis::Vertical.update_offset(handle, offset.y - px(24.0)),
        "pageup" if axes.vertical => {
            Axis::Vertical.update_offset(handle, offset.y + viewport.height);
        }
        "pagedown" if axes.vertical => {
            Axis::Vertical.update_offset(handle, offset.y - viewport.height);
        }
        _ => return false,
    }
    true
}
