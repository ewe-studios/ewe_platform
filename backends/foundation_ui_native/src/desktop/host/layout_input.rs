//! Dispatch native panel drops and divider gestures through named actions.

use foundation_ui::shared::{
    layout::{
        DOCK_PANEL_DRAG_CLASS, DOCK_SPLIT_DROP_CLASS, GRID_CELL_DROP_CLASS, GRID_TILE_DRAG_CLASS,
        RESIZABLE_FIXED_PANE_CLASS, RESIZABLE_PANE_CLASS, SPLITTER_HORIZONTAL_CLASS,
        SPLITTER_VERTICAL_CLASS,
    },
    slider::{SliderKey, SliderRange},
};
use gpui::{
    div, px, AccessibleAction, AnyElement, AppContext, Context, Div, InteractiveElement,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement, Pixels, Point, Render, Role, Stateful, StatefulInteractiveElement, Styled,
    Window,
};

use super::{find_node_id, ButtonFocusKey, DesktopNode, Surface};

#[derive(Clone, Copy, PartialEq, Eq)]
enum DragKind {
    Dock,
    Grid,
}

struct LayoutDrag {
    kind: DragKind,
    value: String,
}

struct DragPreview(String);

impl Render for DragPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_2()
            .py_1()
            .rounded_md()
            .bg(gpui::rgb(0x0024_57C5))
            .text_color(gpui::white())
            .child(self.0.clone())
    }
}

fn has_class(node: &DesktopNode, class: &str) -> bool {
    node.classes()
        .split_ascii_whitespace()
        .any(|name| name == class)
}

pub(super) fn is_fixed_pane(node: &DesktopNode) -> bool {
    has_class(node, RESIZABLE_FIXED_PANE_CLASS)
}

pub(super) fn bind_drag_and_drop(
    mut view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    if !node.is_enabled() || surface.core.is_none() {
        return view;
    }
    for (kind, handle, target) in [
        (DragKind::Dock, DOCK_PANEL_DRAG_CLASS, DOCK_SPLIT_DROP_CLASS),
        (DragKind::Grid, GRID_TILE_DRAG_CLASS, GRID_CELL_DROP_CLASS),
    ] {
        if has_class(node, handle) {
            if let Some(value) = node.value().filter(|value| !value.is_empty()) {
                let label = node
                    .label()
                    .or_else(|| node.text())
                    .unwrap_or(value)
                    .to_owned();
                view = view.on_drag(
                    LayoutDrag {
                        kind,
                        value: value.to_owned(),
                    },
                    move |_, _, _, cx| cx.new(|_| DragPreview(label.clone())),
                );
            }
        } else if has_class(node, target) {
            if let Some((action, event)) = node.tap_action() {
                let action = action.to_owned();
                let surface = cx.entity().downgrade();
                view = view
                    .can_drop(move |value, _, _| {
                        value
                            .downcast_ref::<LayoutDrag>()
                            .is_some_and(|drag| drag.kind == kind)
                    })
                    .on_drop(move |drag: &LayoutDrag, window, cx| {
                        if drag.kind == kind {
                            if let Some(surface) = surface.upgrade() {
                                let mut event = event.clone();
                                event.value.clone_from(&drag.value);
                                surface.update(cx, |surface, cx| {
                                    surface.activate(action.clone(), event, window, cx);
                                });
                            }
                        }
                    });
            }
        }
    }
    view
}

#[derive(Clone, Copy)]
pub(super) enum SplitterAxis {
    Horizontal,
    Vertical,
}

impl SplitterAxis {
    fn position(self, point: Point<Pixels>) -> Pixels {
        match self {
            Self::Horizontal => point.x,
            Self::Vertical => point.y,
        }
    }

    fn key(self, name: &str) -> Option<SliderKey> {
        match (self, name) {
            (Self::Horizontal, "left") | (Self::Vertical, "up") => Some(SliderKey::Decrease),
            (Self::Horizontal, "right") | (Self::Vertical, "down") => Some(SliderKey::Increase),
            (_, "home") => Some(SliderKey::Home),
            (_, "end") => Some(SliderKey::End),
            _ => None,
        }
    }
}

pub(super) fn splitter_axis(node: &DesktopNode) -> Option<SplitterAxis> {
    if has_class(node, SPLITTER_HORIZONTAL_CLASS) {
        Some(SplitterAxis::Horizontal)
    } else if has_class(node, SPLITTER_VERTICAL_CLASS) {
        Some(SplitterAxis::Vertical)
    } else {
        None
    }
}

pub(super) struct DividerGesture {
    key: ButtonFocusKey,
    origin: Pixels,
    range: SliderRange,
    axis: SplitterAxis,
    start: u32,
    value: u32,
}

fn size_at(drag: &DividerGesture, range: SliderRange, at: Pixels) -> u32 {
    let shift: f32 = (at - drag.origin).into();
    let value = (f64::from(drag.start) + f64::from(shift))
        .round()
        .clamp(f64::from(range.min()), f64::from(range.max()));
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "The rounded value is clamped to the valid u32 divider range"
    )]
    let value = value as u32;
    range.snap(value)
}

pub(super) fn move_splitter(
    surface: &mut Surface,
    event: &MouseMoveEvent,
    _: &mut Window,
    cx: &mut Context<Surface>,
) {
    if let Some(drag) = surface.divider_drag.as_mut() {
        if event.dragging() {
            let value = size_at(drag, drag.range, drag.axis.position(event.position));
            if drag.value != value {
                drag.value = value;
                cx.notify();
            }
        }
    }
}

pub(super) fn preview(surface: &Surface, pane: &DesktopNode) -> Option<(SplitterAxis, Pixels)> {
    if !has_class(pane, RESIZABLE_PANE_CLASS) {
        return None;
    }
    let drag = surface.divider_drag.as_ref()?;
    let group = find_node_id(surface.view.root(), pane.parent())?;
    let divider = group
        .children()
        .iter()
        .find(|node| ButtonFocusKey::from(*node) == drag.key)?;
    #[expect(
        clippy::cast_precision_loss,
        reason = "The pane size is converted to GPUI pixel precision"
    )]
    let size = px(drag.value as f32);
    Some((splitter_axis(divider)?, size))
}

pub(super) fn splitter(
    view: Stateful<Div>,
    node: &DesktopNode,
    axis: SplitterAxis,
    surface: &Surface,
    cx: &Context<Surface>,
) -> AnyElement {
    let Some((range, value)) = node.slider_range().zip(node.slider_value()) else {
        return view.into_any_element();
    };
    let key = ButtonFocusKey::from(node);
    let mut view = view
        .role(Role::Splitter)
        .aria_label(node.label().unwrap_or_default().to_owned())
        .aria_numeric_value(f64::from(value))
        .aria_min_numeric_value(f64::from(range.min()))
        .aria_max_numeric_value(f64::from(range.max()))
        .aria_disabled(node.change_action().is_none())
        .flex_shrink_0()
        .min_h_4()
        .min_w_4()
        .bg(gpui::rgb(0x0081_90A8));
    view = match axis {
        SplitterAxis::Horizontal => view.w_4().h_full().cursor_col_resize(),
        SplitterAxis::Vertical => view.h_4().w_full().cursor_row_resize(),
    };
    let Some(handle) = surface.button_focus.get(&key) else {
        return view.into_any_element();
    };
    let down_key = key.clone();
    let keyboard_node = node.clone();
    let release_node = node.clone();
    let outside_node = node.clone();
    view = view
        .track_focus(handle)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |surface, event: &MouseDownEvent, _, cx| {
                if !surface.pending {
                    surface.divider_drag = Some(DividerGesture {
                        key: down_key.clone(),
                        origin: axis.position(event.position),
                        range,
                        axis,
                        start: value,
                        value,
                    });
                    cx.notify();
                }
            }),
        )
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(move |surface, event: &MouseUpEvent, window, cx| {
                release(
                    surface,
                    &release_node,
                    axis.position(event.position),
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
                    &outside_node,
                    axis.position(event.position),
                    window,
                    cx,
                );
            }),
        )
        .on_key_down(
            cx.listener(move |surface, event: &KeyDownEvent, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                if let Some(requested) = axis
                    .key(&event.keystroke.key)
                    .and_then(|key| range.key_value(value, key))
                {
                    activate(surface, &keyboard_node, requested, window, cx);
                    cx.stop_propagation();
                }
            }),
        );
    for (action, increase) in [
        (AccessibleAction::Increment, true),
        (AccessibleAction::Decrement, false),
    ] {
        let node = node.clone();
        let surface = cx.entity().downgrade();
        view = view.on_a11y_action(action, move |_, window, cx| {
            if let Some(surface) = surface.upgrade() {
                surface.update(cx, |surface, cx| {
                    activate(surface, &node, range.advance(value, increase), window, cx);
                });
            }
        });
    }
    view.into_any_element()
}

fn release(
    surface: &mut Surface,
    node: &DesktopNode,
    at: Pixels,
    window: &mut Window,
    cx: &mut Context<Surface>,
) {
    if surface
        .divider_drag
        .as_ref()
        .is_some_and(|drag| drag.key == ButtonFocusKey::from(node))
    {
        if let Some((drag, range)) = surface.divider_drag.take().zip(node.slider_range()) {
            activate(surface, node, size_at(&drag, range, at), window, cx);
            cx.notify();
        }
    }
}

fn activate(
    surface: &mut Surface,
    node: &DesktopNode,
    value: u32,
    window: &mut Window,
    cx: &mut Context<Surface>,
) {
    if let Some((action, event)) = node.slider_action(value) {
        surface.activate(action.to_owned(), event, window, cx);
    }
}
