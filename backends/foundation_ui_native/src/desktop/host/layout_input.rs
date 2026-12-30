//! Dispatch native panel drops and divider gestures through named actions.

use std::{cell::Cell, collections::BTreeMap, rc::Rc};

use foundation_ui::shared::{
    layout::{
        DOCK_GROUP_DROP_CLASS, DOCK_PANEL_DRAG_CLASS, DOCK_SPLIT_DROP_CLASS, GRID_CANVAS_CLASS,
        GRID_CELL_DROP_CLASS, GRID_TILE_CLASS, GRID_TILE_DRAG_CLASS, GRID_TILE_HANDLE_CLASS,
        GRID_TILE_RESIZE_CLASS, RESIZABLE_FIXED_PANE_CLASS, RESIZABLE_PANE_CLASS,
        SPLITTER_HIDDEN_CLASS, SPLITTER_HORIZONTAL_CLASS, SPLITTER_REVERSE_CLASS,
        SPLITTER_TARGET_PREFIX, SPLITTER_VERTICAL_CLASS,
    },
    rows::{LIST_DRAGGABLE_CLASS, LIST_RECORD_CLASS, LIST_VIEWPORT_CLASS},
    slider::{SliderKey, SliderRange},
};
use gpui::{
    div, point, px, size, AccessibleAction, AnyElement, App, AppContext, AvailableSpace, Bounds,
    Context, Div, Element, ElementId, GlobalElementId, InspectorElementId, InteractiveElement,
    IntoElement, KeyDownEvent, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, Point, Render, Role, Stateful,
    StatefulInteractiveElement, Styled, Window,
};

use super::{
    find_node_id,
    motion::{Easing, MotionRuntime},
    ButtonFocusKey, DesktopNode, Surface,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum DragKind {
    Dock,
    Grid,
}

struct LayoutDrag {
    kind: DragKind,
    value: String,
    dock_drop: Rc<Cell<Option<&'static str>>>,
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

fn class_suffix<'a>(node: &'a DesktopNode, prefix: &str) -> Option<&'a str> {
    node.classes()
        .split_ascii_whitespace()
        .find_map(|name| name.strip_prefix(prefix))
}

fn class_usize(node: &DesktopNode, prefix: &str) -> Option<usize> {
    class_suffix(node, prefix)?.parse::<usize>().ok()
}

fn class_f32(node: &DesktopNode, prefix: &str) -> Option<f32> {
    class_suffix(node, prefix)?.parse::<f32>().ok()
}

pub(super) fn is_fixed_pane(node: &DesktopNode) -> bool {
    has_class(node, RESIZABLE_FIXED_PANE_CLASS)
}

pub(super) fn is_grid_canvas(node: &DesktopNode) -> bool {
    has_class(node, GRID_CANVAS_CLASS)
}

pub(super) fn is_grid_tile(node: &DesktopNode) -> bool {
    has_class(node, GRID_TILE_CLASS)
}

pub(super) fn is_grid_resize(node: &DesktopNode) -> bool {
    has_class(node, GRID_TILE_RESIZE_CLASS)
}

pub(super) fn is_dock_group_drop(node: &DesktopNode) -> bool {
    has_class(node, DOCK_GROUP_DROP_CLASS)
}

fn bind_context(
    view: Stateful<Div>,
    node: &DesktopNode,
    rtl: bool,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    let id = node.id();
    let region = has_class(node, "menu-region");
    let view = view.on_mouse_down(
        MouseButton::Right,
        cx.listener(move |surface, press: &MouseDownEvent, window, cx| {
            let root = surface.view.root();
            let command = super::collection_input::tree_context(root, id)
                .or_else(|| button_context(root, id));
            if let Some((action, event)) = command {
                let action = action.to_owned();
                if region {
                    surface.context_origin = find_node_id(root, id)
                        .and_then(DesktopNode::name)
                        .map(|name| super::menu_input::Origin::new(name, press.position));
                }
                surface.focus_node(id, window, cx);
                surface.activate(action, event, window, cx);
                cx.stop_propagation();
            }
        }),
    );
    let editable = has_class(node, "tab-editable");
    if !editable && !has_class(node, "context-trigger") {
        return view;
    }
    view.on_key_down(cx.listener(move |surface, key: &KeyDownEvent, window, cx| {
        let stroke = &key.keystroke;
        if key.is_held || stroke.modifiers.number_of_modifiers() != 1 {
            return;
        }
        let command = match stroke.key.as_str() {
            "f10" if stroke.modifiers.shift => "context",
            "left" | "right" if editable && stroke.modifiers.alt => {
                if (stroke.key == "right") == rtl {
                    "previous"
                } else {
                    "next"
                }
            }
            _ => return,
        };
        if let Some((action, mut event)) = find_node_id(surface.view.root(), id)
            .filter(|node| has_context(node))
            .and_then(DesktopNode::tap_action)
        {
            if region {
                surface.context_origin = None;
            } else {
                event.value = format!("{command}:{}", event.value);
            }
            surface.activate(action.to_owned(), event, window, cx);
            cx.stop_propagation();
        }
    }))
}

fn has_context(node: &DesktopNode) -> bool {
    has_class(node, "tab-editable") || has_class(node, "context-trigger")
}

fn button_context(root: &DesktopNode, id: u32) -> Option<(&str, crate::EventInput)> {
    let button = find_node_id(root, id).filter(|node| has_context(node))?;
    let (action, mut event) = button.tap_action()?;
    if !has_class(button, "menu-region") {
        event.value = format!("context:{}", event.value);
    }
    Some((action, event))
}

fn tab_parent(root: &DesktopNode, node: &DesktopNode) -> u32 {
    find_node_id(root, node.parent())
        .filter(|parent| has_class(parent, "button-with-content"))
        .map_or_else(|| node.parent(), DesktopNode::parent)
}

struct TabDrag {
    drop_side: std::cell::Cell<Option<(u32, bool)>>,
    parent: u32,
    source: u32,
    value: String,
}

fn bind_tab_move(
    view: Stateful<Div>,
    node: &DesktopNode,
    parent: u32,
    rtl: bool,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    let Some((_, event)) = node
        .tap_action()
        .filter(|(_, event)| !event.value.is_empty())
    else {
        return view;
    };
    let target = node.id();
    let label = node.label().unwrap_or(&event.value).to_owned();
    let surface = cx.entity().downgrade();
    view.on_drag(
        TabDrag {
            drop_side: std::cell::Cell::new(None),
            parent,
            source: target,
            value: event.value,
        },
        move |_, _, _, cx| cx.new(|_| DragPreview(label.clone())),
    )
    .on_drag_move::<TabDrag>(move |event, _, cx| {
        if event.bounds.contains(&event.event.position) {
            let after = (event.event.position.x >= event.bounds.center().x) != rtl;
            event.drag(cx).drop_side.set(Some((target, after)));
        }
    })
    .can_drop(move |value, _, _| {
        value
            .downcast_ref::<TabDrag>()
            .is_some_and(|drag| drag.parent == parent && drag.source != target)
    })
    .on_drop(move |drag: &TabDrag, window, cx| {
        if let Some(surface) = surface.upgrade() {
            surface.update(cx, |surface, cx| {
                let root = surface.view.root();
                let editable = |id| {
                    find_node_id(root, id).filter(|node| {
                        tab_parent(root, node) == parent
                            && node.is_enabled()
                            && !node.is_hidden()
                            && has_class(node, "tab-editable")
                    })
                };
                if drag.source == target
                    || drag.parent != parent
                    || editable(drag.source).and_then(DesktopNode::value) != Some(&drag.value)
                {
                    return;
                }
                if let Some((action, mut event)) =
                    editable(target).and_then(DesktopNode::tap_action)
                {
                    let Some((_, after)) = drag.drop_side.get().filter(|(id, _)| *id == target)
                    else {
                        return;
                    };
                    let position = if after { "after" } else { "before" };
                    event.value = format!("{position}:{}", drag.value);
                    surface.activate(action.to_owned(), event, window, cx);
                }
            });
        }
    })
}

struct ListRowDrag {
    source_id: u32,
    source_order: Option<usize>,
    value: String,
}

fn list_row_order(root: &DesktopNode, target_id: u32) -> Option<usize> {
    fn collect(node: &DesktopNode, rows: &mut Vec<u32>) {
        if node.is_hidden() {
            return;
        }
        if has_class(node, LIST_RECORD_CLASS) {
            rows.push(node.id());
        }
        for child in node.children() {
            collect(child, rows);
        }
    }
    let mut rows = Vec::new();
    collect(root, &mut rows);
    rows.into_iter().position(|id| id == target_id)
}

fn is_adjacent_list_gap(
    source_order: Option<usize>,
    target_order: Option<usize>,
    after: bool,
) -> bool {
    let (Some(src), Some(dst)) = (source_order, target_order) else {
        return false;
    };
    if src == dst {
        return true;
    }
    if after {
        dst + 1 == src
    } else {
        dst == src + 1
    }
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
    view = super::menu_input::button(view, node, cx);
    if has_class(node, LIST_RECORD_CLASS) {
        return bind_list_record(view, node, surface, cx);
    }
    if has_class(node, LIST_VIEWPORT_CLASS) {
        return view;
    }
    if has_class(node, "tree-item") || has_context(node) {
        let root = surface.view.root();
        let rtl = super::match_node_direction(root, node.id(), super::DesktopDirection::default())
            .is_some_and(|(_, direction)| direction == super::DesktopDirection::RightToLeft);
        view = bind_context(view, node, rtl, cx);
        if has_class(node, "tab-editable") {
            return bind_tab_move(view, node, tab_parent(root, node), rtl, cx);
        }
    }
    if has_class(node, "data-table-record") {
        view = bind_data_table_record(view, node, cx);
    }
    bind_layout_drop(view, node, cx)
}

fn bind_list_record(
    mut view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    let id = node.id();
    view = view
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |surface, _, window, cx| {
                if let Some((action, mut input)) = find_node_id(surface.view.root(), id)
                    .filter(|row| row.is_enabled() && has_class(row, LIST_RECORD_CLASS))
                    .and_then(DesktopNode::tap_action)
                {
                    input.value = format!("context:{}", input.value);
                    surface.focus_node(id, window, cx);
                    surface.activate(action.to_owned(), input, window, cx);
                    cx.stop_propagation();
                }
            }),
        )
        .on_key_down(cx.listener(move |surface, event: &KeyDownEvent, window, cx| {
            let key = &event.keystroke;
            let cmd = match key.key.as_str() {
                "up" if key.modifiers.number_of_modifiers() == 0 => "key:up",
                "down" if key.modifiers.number_of_modifiers() == 0 => "key:down",
                "escape" if key.modifiers.number_of_modifiers() == 0 => "key:escape",
                "enter"
                    if key.modifiers.number_of_modifiers() == 0
                        || (key.modifiers.number_of_modifiers() == 1
                            && (key.modifiers.platform || key.modifiers.control)) =>
                {
                    "key:confirm"
                }
                _ => return,
            };
            if let Some((action, mut input)) = find_node_id(surface.view.root(), id)
                .filter(|row| row.is_enabled() && has_class(row, LIST_RECORD_CLASS))
                .and_then(DesktopNode::tap_action)
            {
                cmd.clone_into(&mut input.value);
                surface.activate(action.to_owned(), input, window, cx);
                cx.stop_propagation();
            }
        }));
    if !has_class(node, LIST_DRAGGABLE_CLASS) {
        return view;
    }
    bind_list_drag(view, node, surface, cx)
}

fn bind_list_drag(
    view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    let id = node.id();
    let Some((action, event)) = node
        .tap_action()
        .filter(|(_, event)| !event.value.is_empty())
    else {
        return view;
    };
    let label = node
        .label()
        .or_else(|| node.text())
        .unwrap_or(&event.value)
        .to_owned();
    let source_order = list_row_order(surface.view.root(), id);
    let action = action.to_owned();
    let move_surface = cx.entity().downgrade();
    let drop_surface = cx.entity().downgrade();
    let row_value = event.value.clone();
    view.on_drag(
        ListRowDrag {
            source_id: id,
            source_order,
            value: row_value.clone(),
        },
        move |_, _, _, cx| cx.new(|_| DragPreview(label.clone())),
    )
    .can_drop(move |value, _, _| value.downcast_ref::<ListRowDrag>().is_some())
    .on_drag_move::<ListRowDrag>(move |drag_event, _, cx| {
        let drag = drag_event.drag(cx);
        let src_id = drag.source_id;
        let src_order = drag.source_order;
        if let Some(surface_entity) = move_surface.upgrade() {
            surface_entity.update(cx, |surface, cx| {
                if drag_event.bounds.contains(&drag_event.event.position) {
                    let after = drag_event.event.position.y >= drag_event.bounds.center().y;
                    let dst_order = list_row_order(surface.view.root(), id);
                    let next = if src_id == id || is_adjacent_list_gap(src_order, dst_order, after)
                    {
                        None
                    } else {
                        Some((id, after))
                    };
                    if surface.list_insertion != next {
                        surface.list_insertion = next;
                        cx.notify();
                    }
                } else if surface
                    .list_insertion
                    .is_some_and(|(target, _)| target == id)
                {
                    surface.list_insertion = None;
                    cx.notify();
                }
            });
        }
    })
    .on_drop(move |drag: &ListRowDrag, window, cx| {
        if let Some(surface_entity) = drop_surface.upgrade() {
            surface_entity.update(cx, |surface, cx| {
                let after = surface
                    .list_insertion
                    .filter(|(target, _)| *target == id)
                    .is_some_and(|(_, after)| after);
                let dst_order = list_row_order(surface.view.root(), id);
                surface.list_insertion = None;
                if drag.source_id == id
                    || is_adjacent_list_gap(drag.source_order, dst_order, after)
                {
                    cx.notify();
                    return;
                }
                let pos = if after { "after" } else { "before" };
                let mut drop_event = event.clone();
                drop_event.value = format!("drop:{pos}:{}:{}", drag.value, row_value);
                surface.activate(action.clone(), drop_event, window, cx);
            });
        }
    })
}

fn bind_data_table_record(
    view: Stateful<Div>,
    node: &DesktopNode,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    let id = node.id();
    view.on_key_down(
        cx.listener(move |surface, event: &KeyDownEvent, window, cx| {
            let key = &event.keystroke;
            if key.modifiers.number_of_modifiers() != 0
                || !matches!(key.key.as_str(), "up" | "down")
            {
                return;
            }
            if let Some((action, mut input)) = find_node_id(surface.view.root(), id)
                .filter(|row| row.is_enabled() && has_class(row, "data-table-record"))
                .and_then(DesktopNode::tap_action)
            {
                input.value = format!("{}:{}", key.key, input.value);
                surface.activate(action.to_owned(), input, window, cx);
                cx.stop_propagation();
            }
        }),
    )
}

fn bind_layout_drop(
    mut view: Stateful<Div>,
    node: &DesktopNode,
    cx: &Context<Surface>,
) -> Stateful<Div> {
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
                        dock_drop: Rc::new(Cell::new(None)),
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

pub(super) fn bind_dock_group_drop(
    view: Stateful<Div>,
    node: &DesktopNode,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    let Some((action, event)) = node.tap_action() else {
        return view;
    };
    let group_id = class_suffix(node, "dock-target-")
        .or_else(|| node.value())
        .unwrap_or_default()
        .to_owned();
    let action = action.to_owned();
    let surface = cx.entity().downgrade();
    view.can_drop(|value, _, _| {
        value
            .downcast_ref::<LayoutDrag>()
            .is_some_and(|drag| drag.kind == DragKind::Dock)
    })
    .on_drag_move::<LayoutDrag>(move |event, _, cx| {
        if event.bounds.contains(&event.event.position) {
            let bounds = event.bounds;
            let pos = event.event.position;
            let zone = if pos.x < bounds.left() + bounds.size.width * 0.2 {
                "left"
            } else if pos.x > bounds.right() - bounds.size.width * 0.2 {
                "right"
            } else if pos.y < bounds.top() + bounds.size.height * 0.2 {
                "top"
            } else if pos.y > bounds.bottom() - bounds.size.height * 0.2 {
                "bottom"
            } else {
                "center"
            };
            event.drag(cx).dock_drop.set(Some(zone));
        }
    })
    .on_drop(move |drag: &LayoutDrag, window, cx| {
        if drag.kind == DragKind::Dock {
            if let Some(surface) = surface.upgrade() {
                let zone = drag.dock_drop.get().unwrap_or("center");
                let mut event = event.clone();
                event.value = format!("drop:{zone}:{group_id}:{}", drag.value);
                surface.update(cx, |surface, cx| {
                    surface.activate(action.clone(), event, window, cx);
                });
            }
        }
    })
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

    fn key(self, name: &str, reverse: bool) -> Option<SliderKey> {
        let key = match (self, name) {
            (Self::Horizontal, "left") | (Self::Vertical, "up") => SliderKey::Decrease,
            (Self::Horizontal, "right") | (Self::Vertical, "down") => SliderKey::Increase,
            (_, "home") => return Some(SliderKey::Home),
            (_, "end") => return Some(SliderKey::End),
            _ => return None,
        };
        if reverse {
            Some(match key {
                SliderKey::Decrease => SliderKey::Increase,
                SliderKey::Increase => SliderKey::Decrease,
                other => other,
            })
        } else {
            Some(key)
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
    target_pane: Option<String>,
    origin: Pixels,
    range: SliderRange,
    axis: SplitterAxis,
    reverse: bool,
    start: u32,
    value: u32,
    moved: bool,
}

fn size_at(drag: &DividerGesture, range: SliderRange, at: Pixels) -> u32 {
    let shift: f32 = if drag.reverse {
        (drag.origin - at).into()
    } else {
        (at - drag.origin).into()
    };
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
            drag.moved = true;
            let value = size_at(drag, drag.range, drag.axis.position(event.position));
            if drag.value != value {
                drag.value = value;
            }
            cx.notify();
        }
    }
    if let Some(drag) = surface.grid_drag.as_mut() {
        if event.dragging() {
            drag.current = event.position;
            let delta = event.position - drag.origin;
            if f32::from(delta.x).abs() > 2.0 || f32::from(delta.y).abs() > 2.0 {
                drag.moved = true;
            }
            cx.notify();
        }
    }
}

pub(super) fn preview(surface: &Surface, pane: &DesktopNode) -> Option<(SplitterAxis, Pixels)> {
    if !has_class(pane, RESIZABLE_PANE_CLASS) {
        return None;
    }
    let drag = surface.divider_drag.as_ref()?;
    if let Some(target) = drag.target_pane.as_deref() {
        if pane.name() != Some(target) {
            return None;
        }
    }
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

#[cfg(feature = "desktop-headless-tests")]
fn measured_splitter_value(
    node: &DesktopNode,
    axis: SplitterAxis,
    range: SliderRange,
    target_pane: Option<&str>,
    surface: &Surface,
) -> Option<u32> {
    if !has_class(node, "layout-splitter-measured") {
        return None;
    }
    let bounds = target_pane
        .and_then(|name| surface.previous_measured_bounds.borrow().get(name).copied())?;
    let extent = match axis {
        SplitterAxis::Horizontal => f32::from(bounds.size.width),
        SplitterAxis::Vertical => f32::from(bounds.size.height),
    };
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Measured pixel extents are positive and bounded"
    )]
    let rounded = extent.round().max(0.0) as u32;
    Some(rounded.clamp(range.min(), range.max()))
}

#[cfg(not(feature = "desktop-headless-tests"))]
fn measured_splitter_value(
    _node: &DesktopNode,
    _axis: SplitterAxis,
    _range: SliderRange,
    _target_pane: Option<&str>,
    _surface: &Surface,
) -> Option<u32> {
    None
}

fn splitter_mark_style(
    surface: &Surface,
    node: &DesktopNode,
    key: &ButtonFocusKey,
) -> Option<(f32, u32)> {
    let (target_length, target_alpha) =
        if let Some(drag) = surface.divider_drag.as_ref().filter(|drag| &drag.key == key) {
            if drag.moved {
                (44.0_f32, 230.0_f32)
            } else {
                (28.0_f32, 153.0_f32)
            }
        } else if surface.hovered_splitter.as_ref() == Some(key) {
            (20.0_f32, 89.0_f32)
        } else {
            (20.0_f32, 0.0_f32)
        };
    let fast = surface.motion.tokens().duration_fast;
    let id_key = node
        .name()
        .map_or_else(|| node.id().to_string(), str::to_owned);
    let length = surface.motion.transition(
        format!("splitter-len:{id_key}"),
        target_length,
        fast,
        Easing::EaseOutCubic,
    );
    let alpha = surface.motion.transition(
        format!("splitter-alpha:{id_key}"),
        target_alpha,
        fast,
        Easing::EaseOutCubic,
    );
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Animated alpha is clamped to [0.0, 255.0]"
    )]
    let alpha_u32 = alpha.round().clamp(0.0, 255.0) as u32;
    (alpha_u32 > 0).then_some((length, alpha_u32))
}

pub(super) fn splitter(
    view: Stateful<Div>,
    node: &DesktopNode,
    axis: SplitterAxis,
    surface: &Surface,
    dark: bool,
    cx: &Context<Surface>,
) -> AnyElement {
    let Some((range, raw_value)) = node.slider_range().zip(node.slider_value()) else {
        return view.into_any_element();
    };
    let key = ButtonFocusKey::from(node);
    let reverse = has_class(node, SPLITTER_REVERSE_CLASS);
    let hidden_line = has_class(node, SPLITTER_HIDDEN_CLASS);
    let target_pane = class_suffix(node, SPLITTER_TARGET_PREFIX).map(str::to_owned);
    let value = measured_splitter_value(node, axis, range, target_pane.as_deref(), surface)
        .unwrap_or(raw_value);
    let mark_style = splitter_mark_style(surface, node, &key);
    let view = configure_splitter_frame(
        view,
        node,
        axis,
        value,
        range,
        dark,
        hidden_line,
        mark_style,
    );
    let Some(handle) = surface.button_focus.get(&key) else {
        return view.into_any_element();
    };
    bind_splitter_events(view, node, axis, value, range, reverse, target_pane, key, handle, cx)
        .into_any_element()
}

#[expect(
    clippy::too_many_arguments,
    reason = "Splitter input handlers need the node, range, target, focus key, and handle"
)]
fn bind_splitter_events(
    view: Stateful<Div>,
    node: &DesktopNode,
    axis: SplitterAxis,
    value: u32,
    range: SliderRange,
    reverse: bool,
    target_pane: Option<String>,
    key: ButtonFocusKey,
    handle: &gpui::FocusHandle,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    let hover_key = key.clone();
    let down_key = key;
    let keyboard_node = node.clone();
    let release_node = node.clone();
    let outside_node = node.clone();
    let mut view = view
        .track_focus(handle)
        .on_hover(cx.listener(move |surface, entered: &bool, _, cx| {
            if *entered {
                surface.hovered_splitter = Some(hover_key.clone());
            } else if surface.hovered_splitter.as_ref() == Some(&hover_key) {
                surface.hovered_splitter = None;
            }
            cx.notify();
        }))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |surface, event: &MouseDownEvent, _, cx| {
                if !surface.pending {
                    surface.divider_drag = Some(DividerGesture {
                        key: down_key.clone(),
                        target_pane: target_pane.clone(),
                        origin: axis.position(event.position),
                        range,
                        axis,
                        reverse,
                        start: value,
                        value,
                        moved: false,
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
                    .key(&event.keystroke.key, reverse)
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
    view
}

#[expect(
    clippy::too_many_arguments,
    reason = "Splitter frame configuration groups the visual styling inputs cleanly"
)]
fn configure_splitter_frame(
    mut view: Stateful<Div>,
    node: &DesktopNode,
    axis: SplitterAxis,
    value: u32,
    range: SliderRange,
    dark: bool,
    hidden_line: bool,
    mark_style: Option<(f32, u32)>,
) -> Stateful<Div> {
    let line_color = if dark {
        gpui::rgb(0x0027_272a)
    } else {
        gpui::rgb(0x00e1_e1e1)
    };
    let mark_rgb = if dark { 0x00a1_a1aa_u32 } else { 0x0071_717a_u32 };

    view = view
        .role(Role::Splitter)
        .aria_label(node.label().unwrap_or_default().to_owned())
        .aria_numeric_value(f64::from(value))
        .aria_min_numeric_value(f64::from(range.min()))
        .aria_max_numeric_value(f64::from(range.max()))
        .aria_disabled(node.change_action().is_none())
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0();
    view = match axis {
        SplitterAxis::Horizontal => view
            .w(px(9.0))
            .ml(px(-4.0))
            .mr(px(-4.0))
            .h_full()
            .cursor_col_resize(),
        SplitterAxis::Vertical => view
            .h(px(9.0))
            .mt(px(-4.0))
            .mb(px(-4.0))
            .w_full()
            .cursor_row_resize(),
    };
    if !hidden_line {
        let line = match axis {
            SplitterAxis::Horizontal => div().w(px(1.0)).h_full().bg(line_color),
            SplitterAxis::Vertical => div().h(px(1.0)).w_full().bg(line_color),
        };
        view = view.child(line);
    }
    if let Some((length, alpha)) = mark_style {
        let mark_color = gpui::rgba((mark_rgb << 8) | alpha);
        let mark = match axis {
            SplitterAxis::Horizontal => div()
                .absolute()
                .w(px(3.0))
                .h(px(length))
                .rounded(px(1.5))
                .bg(mark_color),
            SplitterAxis::Vertical => div()
                .absolute()
                .h(px(3.0))
                .w(px(length))
                .rounded(px(1.5))
                .bg(mark_color),
        };
        view = view.child(mark);
    }
    view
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

#[derive(Clone, Copy, Eq, PartialEq)]
enum GridDragMode {
    Move,
    Resize,
}

pub(super) struct GridGesture {
    canvas_id: String,
    action: String,
    event: crate::EventInput,
    tile_id: String,
    tile_node_id: u32,
    mode: GridDragMode,
    origin: Point<Pixels>,
    current: Point<Pixels>,
    moved: bool,
    cols: usize,
    row_height: f32,
    gap: f32,
    col_width: f32,
    orig_x: usize,
    orig_y: usize,
    orig_w: usize,
    orig_h: usize,
    min_w: usize,
    min_h: usize,
    max_w: Option<usize>,
    max_h: Option<usize>,
    can_modify: bool,
}

impl GridGesture {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        clippy::cast_sign_loss,
        reason = "Grid coordinates and column counts are small bounded integers"
    )]
    fn target_rect(&self) -> (usize, usize, usize, usize) {
        let dx: f32 = (self.current.x - self.origin.x).into();
        let dy: f32 = (self.current.y - self.origin.y).into();
        let col_step = (self.col_width + self.gap).max(1.0);
        let row_step = (self.row_height + self.gap).max(1.0);
        if self.mode == GridDragMode::Resize {
            let dw = (dx / col_step).round() as isize;
            let dh = (dy / row_step).round() as isize;
            let max_w = self
                .max_w
                .unwrap_or_else(|| self.cols.saturating_sub(self.orig_x))
                .min(self.cols.saturating_sub(self.orig_x));
            let w = (self.orig_w as isize + dw)
                .clamp(self.min_w as isize, max_w.max(self.min_w) as isize)
                as usize;
            let max_h = self.max_h.unwrap_or(64);
            let h = (self.orig_h as isize + dh)
                .clamp(self.min_h as isize, max_h.max(self.min_h) as isize)
                as usize;
            (self.orig_x, self.orig_y, w, h)
        } else {
            let dc = (dx / col_step).round() as isize;
            let dr = (dy / row_step).round() as isize;
            let max_col = self.cols.saturating_sub(self.orig_w) as isize;
            let x = (self.orig_x as isize + dc).clamp(0, max_col.max(0)) as usize;
            let y = (self.orig_y as isize + dr).max(0) as usize;
            (x, y, self.orig_w, self.orig_h)
        }
    }
}

#[derive(Clone)]
struct GridTileSpec {
    canvas_id: String,
    action: String,
    event: crate::EventInput,
    tile_id: String,
    tile_node_id: u32,
    cols: usize,
    row_height: f32,
    gap: f32,
    can_modify: bool,
    orig_x: usize,
    orig_y: usize,
    orig_w: usize,
    orig_h: usize,
    min_w: usize,
    min_h: usize,
    max_w: Option<usize>,
    max_h: Option<usize>,
}

impl GridTileSpec {
    fn from_nodes(canvas: &DesktopNode, tile: &DesktopNode) -> Option<Self> {
        let action = canvas.change_action()?.to_owned();
        let event = canvas.text_input_event("change");
        let editable = has_class(canvas, "grid-editable");
        let one_column = has_class(canvas, "grid-one-column");
        let pinned = has_class(tile, "grid-pinned");
        Some(Self {
            canvas_id: canvas.name().unwrap_or_default().to_owned(),
            action,
            event,
            tile_id: class_suffix(tile, "grid-item-").unwrap_or_default().to_owned(),
            tile_node_id: tile.id(),
            cols: class_usize(canvas, "grid-cols-").unwrap_or(12).max(1),
            row_height: class_f32(canvas, "grid-rowh-").unwrap_or(40.0),
            gap: class_f32(canvas, "grid-gap-").unwrap_or(12.0),
            can_modify: editable && !one_column && !pinned,
            orig_x: class_usize(tile, "grid-x-").unwrap_or(0),
            orig_y: class_usize(tile, "grid-y-").unwrap_or(0),
            orig_w: class_usize(tile, "grid-w-").unwrap_or(1),
            orig_h: class_usize(tile, "grid-h-").unwrap_or(1),
            min_w: class_usize(tile, "grid-minw-").unwrap_or(1),
            min_h: class_usize(tile, "grid-minh-").unwrap_or(1),
            max_w: class_usize(tile, "grid-maxw-"),
            max_h: class_usize(tile, "grid-maxh-"),
        })
    }

    fn into_gesture(self, origin: Point<Pixels>, col_width: f32, mode: GridDragMode) -> GridGesture {
        GridGesture {
            canvas_id: self.canvas_id,
            action: self.action,
            event: self.event,
            tile_id: self.tile_id,
            tile_node_id: self.tile_node_id,
            mode,
            origin,
            current: origin,
            moved: false,
            cols: self.cols,
            row_height: self.row_height,
            gap: self.gap,
            col_width,
            orig_x: self.orig_x,
            orig_y: self.orig_y,
            orig_w: self.orig_w,
            orig_h: self.orig_h,
            min_w: self.min_w,
            min_h: self.min_h,
            max_w: self.max_w,
            max_h: self.max_h,
            can_modify: self.can_modify,
        }
    }
}

pub(super) fn release_grid(
    surface: &mut Surface,
    window: &mut Window,
    cx: &mut Context<Surface>,
) {
    let Some(drag) = surface.grid_drag.take() else {
        return;
    };
    let mut event = drag.event.clone();
    event.event_name = "change".into();
    if !drag.moved || !drag.can_modify {
        if !drag.moved {
            surface.focus_node(drag.tile_node_id, window, cx);
        }
        event.value = format!("select:{}", drag.tile_id);
        surface.activate(drag.action, event, window, cx);
        cx.notify();
        return;
    }
    let (x, y, w, h) = drag.target_rect();
    event.value = match drag.mode {
        GridDragMode::Resize => format!("resize:{}:{w}:{h}", drag.tile_id),
        GridDragMode::Move => format!("move:{}:{x}:{y}", drag.tile_id),
    };
    surface.activate(drag.action, event, window, cx);
    cx.notify();
}

pub(super) fn bind_grid_tile(
    mut view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    dark: bool,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    let Some(canvas) = find_node_id(surface.view.root(), node.parent()) else {
        return view;
    };
    let Some(spec) = GridTileSpec::from_nodes(canvas, node) else {
        return view;
    };
    let col_widths = surface.grid_col_widths.clone();
    if has_class(node, "grid-selected") {
        view = view.border_color(gpui::rgb(if dark { 0x0052_525b } else { 0x0018_181b }));
    }
    let key = ButtonFocusKey::from(node);
    if let Some(handle) = surface.button_focus.get(&key) {
        let focus_color = gpui::rgb(if dark { 0x008e_abff } else { 0x0041_69e1 });
        view = view
            .focusable()
            .tab_stop(true)
            .track_focus(handle)
            .focus_visible(move |style| style.border_2().border_color(focus_color));
    }
    if !has_class(node, "grid-handle-only") {
        let down_spec = spec.clone();
        view = view.on_mouse_down(
            MouseButton::Left,
            cx.listener(move |surface, mouse: &MouseDownEvent, _, cx| {
                if surface.pending || surface.grid_drag.is_some() {
                    return;
                }
                let col_width = col_widths
                    .borrow()
                    .get(&down_spec.canvas_id)
                    .copied()
                    .unwrap_or(60.0);
                surface.grid_drag =
                    Some(down_spec.clone().into_gesture(mouse.position, col_width, GridDragMode::Move));
                cx.notify();
            }),
        );
    }
    view.on_key_down(
        cx.listener(move |surface, key: &KeyDownEvent, window, cx| {
            if key.is_held {
                return;
            }
            let stroke = &key.keystroke;
            if stroke.key == "escape" && surface.grid_drag.take().is_some() {
                cx.notify();
                cx.stop_propagation();
                return;
            }
            let no_other_mods = !stroke.modifiers.control
                && !stroke.modifiers.alt
                && !stroke.modifiers.platform;
            if !no_other_mods {
                return;
            }
            let name = match stroke.key.as_str() {
                "left" | "right" | "up" | "down" => stroke.key.as_str(),
                _ => return,
            };
            let mut ev = spec.event.clone();
            ev.event_name = "change".into();
            ev.value = if stroke.modifiers.shift {
                format!("key:shift-{name}:{}", spec.tile_id)
            } else {
                format!("key:{name}:{}", spec.tile_id)
            };
            surface.activate(spec.action.clone(), ev, window, cx);
            cx.stop_propagation();
        }),
    )
}

pub(super) fn bind_grid_handle(
    view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    if !has_class(node, GRID_TILE_HANDLE_CLASS) {
        return view;
    }
    let root = surface.view.root();
    let mut cursor = find_node_id(root, node.parent());
    let tile = loop {
        let Some(candidate) = cursor else {
            return view;
        };
        if is_grid_tile(candidate) {
            break candidate;
        }
        cursor = find_node_id(root, candidate.parent());
    };
    let Some(canvas) = find_node_id(root, tile.parent()) else {
        return view;
    };
    let Some(spec) = GridTileSpec::from_nodes(canvas, tile) else {
        return view;
    };
    let col_widths = surface.grid_col_widths.clone();
    view.cursor_grab().on_mouse_down(
        MouseButton::Left,
        cx.listener(move |surface, mouse: &MouseDownEvent, _, cx| {
            if surface.pending {
                return;
            }
            let col_width = col_widths
                .borrow()
                .get(&spec.canvas_id)
                .copied()
                .unwrap_or(60.0);
            surface.grid_drag =
                Some(spec.clone().into_gesture(mouse.position, col_width, GridDragMode::Move));
            cx.notify();
            cx.stop_propagation();
        }),
    )
}

pub(super) fn grid_resize_handle(
    view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    dark: bool,
    cx: &Context<Surface>,
) -> AnyElement {
    let Some(tile) = find_node_id(surface.view.root(), node.parent()) else {
        return view.into_any_element();
    };
    let Some(canvas) = find_node_id(surface.view.root(), tile.parent()) else {
        return view.into_any_element();
    };
    let tile_id = class_suffix(tile, "grid-item-").unwrap_or_default().to_owned();
    let hover_id = tile_id.clone();
    let hovered = surface.hovered_grid_resize.as_deref() == Some(tile_id.as_str());
    let alpha: u32 = if hovered { 230 } else { 89 };
    let rgb = if dark { 0x00a1_a1aa_u32 } else { 0x0071_717a_u32 };
    let mark_color = gpui::rgba((rgb << 8) | alpha);
    let corner_mark = div()
        .w(px(6.0))
        .h(px(6.0))
        .border_r(px(2.0))
        .border_b(px(2.0))
        .border_color(mark_color);
    let mut handle = view
        .absolute()
        .bottom_0()
        .right_0()
        .w(px(16.0))
        .h(px(16.0))
        .pr(px(3.0))
        .pb(px(3.0))
        .flex()
        .items_end()
        .justify_end()
        .cursor_nwse_resize()
        .child(corner_mark)
        .on_hover(cx.listener(move |surface, entered: &bool, _, cx| {
            if *entered {
                surface.hovered_grid_resize = Some(hover_id.clone());
            } else if surface.hovered_grid_resize.as_deref() == Some(hover_id.as_str()) {
                surface.hovered_grid_resize = None;
            }
            cx.notify();
        }));
    if let Some(spec) = GridTileSpec::from_nodes(canvas, tile) {
        let col_widths = surface.grid_col_widths.clone();
        handle = handle.on_mouse_down(
            MouseButton::Left,
            cx.listener(move |surface, mouse: &MouseDownEvent, _, cx| {
                if surface.pending {
                    return;
                }
                let col_width = col_widths
                    .borrow()
                    .get(&spec.canvas_id)
                    .copied()
                    .unwrap_or(60.0);
                surface.grid_drag =
                    Some(spec.clone().into_gesture(mouse.position, col_width, GridDragMode::Resize));
                cx.notify();
                cx.stop_propagation();
            }),
        );
    }
    handle.into_any_element()
}

fn px_f32(units: usize) -> f32 {
    f32::from(u16::try_from(units).unwrap_or(u16::MAX))
}

struct ActiveGridDrag {
    id: String,
    target: (usize, usize, usize, usize),
    delta: Point<Pixels>,
    resize: bool,
}

struct GridTileLayout {
    id: String,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    element: AnyElement,
}

struct GridCanvasElement {
    canvas_id: String,
    cols: usize,
    row_height: f32,
    gap: f32,
    one_column: bool,
    dark: bool,
    col_widths: Rc<std::cell::RefCell<BTreeMap<String, f32>>>,
    motion: Rc<MotionRuntime>,
    tiles: Vec<GridTileLayout>,
    active_drag: Option<ActiveGridDrag>,
    placeholder: Option<Bounds<Pixels>>,
}

impl Element for GridCanvasElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let total_rows = if self.one_column {
            self.tiles.iter().map(|tile| tile.h).sum::<usize>()
        } else {
            self.tiles
                .iter()
                .map(|tile| tile.y + tile.h)
                .max()
                .unwrap_or(1)
        }
        .max(1);
        let gap_count = if self.one_column {
            self.tiles.len().saturating_sub(1)
        } else {
            total_rows.saturating_sub(1)
        };
        let total_height =
            px_f32(total_rows) * self.row_height + px_f32(gap_count) * self.gap;
        let mut style = gpui::Style::default();
        style.size.width = gpui::relative(1.0).into();
        style.size.height = px(total_height).into();
        style.flex_shrink = 0.0;
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let canvas_w = f32::from(bounds.size.width).max(1.0);
        let col_w = if self.one_column {
            canvas_w
        } else {
            ((canvas_w - self.gap * px_f32(self.cols.saturating_sub(1))) / px_f32(self.cols))
                .max(1.0)
        };
        if !self.canvas_id.is_empty() {
            self.col_widths
                .borrow_mut()
                .insert(self.canvas_id.clone(), col_w);
        }
        let mut stack_y = 0.0_f32;
        for tile in &mut self.tiles {
            let (tx, ty, tw, th) = if self.one_column {
                let h = px_f32(tile.h) * self.row_height
                    + px_f32(tile.h.saturating_sub(1)) * self.gap;
                let y = stack_y;
                stack_y += h + self.gap;
                (0.0_f32, y, canvas_w, h)
            } else {
                let x = px_f32(tile.x) * (col_w + self.gap);
                let y = px_f32(tile.y) * (self.row_height + self.gap);
                let w = px_f32(tile.w) * col_w + px_f32(tile.w.saturating_sub(1)) * self.gap;
                let h = px_f32(tile.h) * self.row_height
                    + px_f32(tile.h.saturating_sub(1)) * self.gap;
                (x, y, w, h)
            };
            let (draw_x, draw_y, draw_w, draw_h) = if let Some(drag) = self
                .active_drag
                .as_ref()
                .filter(|drag| drag.id == tile.id)
            {
                let (dx, dy, dw, dh) = drag.target;
                let target_x = px_f32(dx) * (col_w + self.gap);
                let target_y = px_f32(dy) * (self.row_height + self.gap);
                let target_w = px_f32(dw) * col_w + px_f32(dw.saturating_sub(1)) * self.gap;
                let target_h =
                    px_f32(dh) * self.row_height + px_f32(dh.saturating_sub(1)) * self.gap;
                self.placeholder = Some(Bounds::new(
                    point(bounds.left() + px(target_x), bounds.top() + px(target_y)),
                    size(px(target_w), px(target_h)),
                ));
                if drag.resize {
                    (tx, ty, target_w, target_h)
                } else {
                    (tx + f32::from(drag.delta.x), ty + f32::from(drag.delta.y), tw, th)
                }
            } else {
                let tokens = self.motion.tokens();
                let prefix = format!("grid:{}:{}", self.canvas_id, tile.id);
                let ax = self.motion.transition(
                    format!("{prefix}:x"),
                    tx,
                    tokens.duration_normal,
                    tokens.easing_move,
                );
                let ay = self.motion.transition(
                    format!("{prefix}:y"),
                    ty,
                    tokens.duration_normal,
                    tokens.easing_move,
                );
                let aw = self.motion.transition(
                    format!("{prefix}:w"),
                    tw,
                    tokens.duration_normal,
                    tokens.easing_move,
                );
                let ah = self.motion.transition(
                    format!("{prefix}:h"),
                    th,
                    tokens.duration_normal,
                    tokens.easing_move,
                );
                (ax, ay, aw, ah)
            };
            tile.element.layout_as_root(
                size(
                    AvailableSpace::Definite(px(draw_w)),
                    AvailableSpace::Definite(px(draw_h)),
                ),
                window,
                cx,
            );
            tile.element.prepaint_at(
                point(bounds.left() + px(draw_x), bounds.top() + px(draw_y)),
                window,
                cx,
            );
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(placeholder) = self.placeholder {
            let fill_color = if self.dark {
                gpui::rgba(0x3f3f_4630)
            } else {
                gpui::rgba(0x1818_1b14)
            };
            let border_color = if self.dark {
                gpui::rgb(0x0071_717a)
            } else {
                gpui::rgb(0x00a1_a1aa)
            };
            window.paint_quad(gpui::quad(
                placeholder,
                px(8.0),
                fill_color,
                px(1.0),
                border_color,
                gpui::BorderStyle::Dashed,
            ));
        }
        let dragged_id = self.active_drag.as_ref().map(|drag| drag.id.as_str());
        for tile in &mut self.tiles {
            if Some(tile.id.as_str()) != dragged_id {
                tile.element.paint(window, cx);
            }
        }
        for tile in &mut self.tiles {
            if Some(tile.id.as_str()) == dragged_id {
                tile.element.paint(window, cx);
            }
        }
    }
}

pub(super) fn grid_canvas(
    node: &DesktopNode,
    children: Vec<(&DesktopNode, AnyElement)>,
    surface: &Surface,
    dark: bool,
) -> AnyElement {
    let canvas_id = node.name().unwrap_or_default().to_owned();
    let cols = class_usize(node, "grid-cols-").unwrap_or(12).max(1);
    let row_height = class_f32(node, "grid-rowh-").unwrap_or(40.0);
    let gap = class_f32(node, "grid-gap-").unwrap_or(12.0);
    let one_column = has_class(node, "grid-one-column");
    let tiles = children
        .into_iter()
        .map(|(child, element)| GridTileLayout {
            id: class_suffix(child, "grid-item-")
                .unwrap_or_default()
                .to_owned(),
            x: class_usize(child, "grid-x-").unwrap_or(0),
            y: class_usize(child, "grid-y-").unwrap_or(0),
            w: class_usize(child, "grid-w-").unwrap_or(1),
            h: class_usize(child, "grid-h-").unwrap_or(1),
            element,
        })
        .collect();
    let active_drag = surface
        .grid_drag
        .as_ref()
        .filter(|drag| drag.moved && drag.canvas_id == canvas_id && drag.can_modify)
        .map(|drag| ActiveGridDrag {
            id: drag.tile_id.clone(),
            target: drag.target_rect(),
            delta: drag.current - drag.origin,
            resize: drag.mode == GridDragMode::Resize,
        });
    GridCanvasElement {
        canvas_id,
        cols,
        row_height,
        gap,
        one_column,
        dark,
        col_widths: surface.grid_col_widths.clone(),
        motion: Rc::clone(&surface.motion),
        tiles,
        active_drag,
        placeholder: None,
    }
    .into_any_element()
}
