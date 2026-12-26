//! Draw and control scroll thumbs from the measured desktop viewport.

use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

use foundation_ui::shared::rows::{
    SCROLLBAR_BOTH_CLASS, SCROLLBAR_HORIZONTAL_CLASS, SCROLLBAR_LEFT_CLASS, SCROLLBAR_TOP_CLASS,
    SCROLLBAR_VERTICAL_CLASS,
};
use gpui::{
    canvas, div, fill, point, px, size, AnyElement, Bounds, Context, DispatchPhase,
    InteractiveElement, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, Point, Role, ScrollHandle, StatefulInteractiveElement,
    Styled,
};

use super::{
    motion::{Easing, MotionRuntime},
    viewport::ScrollKey,
    ButtonFocusKey, DesktopNode, Surface,
};
use crate::desktop::keyboard::has_class;

const TRACK_WIDTH: f32 = 14.0;
const TRACK_PADDING: f32 = 2.0;
const MIN_THUMB_LENGTH: f32 = 18.0;
const REST_THUMB_WIDTH: f32 = 6.0;
const ACTIVE_THUMB_WIDTH: f32 = TRACK_WIDTH - TRACK_PADDING;
const FADE_IN_DURATION: Duration = Duration::from_millis(120);
const IDLE_HOLD_DURATION: Duration = Duration::from_millis(2000);
const FADE_OUT_DURATION: Duration = Duration::from_millis(180);
const WIDEN_DURATION: Duration = Duration::from_millis(180);

/// Class that keeps a scrollbar visible even when idle.
const SCROLLBAR_ALWAYS_CLASS: &str = "scrollbar-always";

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

/// Per-viewport scrollbar auto-hide and hover state.
#[derive(Clone, Copy, Default)]
pub(super) struct BarState {
    hovered: bool,
    last_activity: Option<Instant>,
    last_offset: Option<Point<Pixels>>,
}

/// Collection of scrollbar auto-hide states owned by `Surface`.
#[derive(Default)]
pub(super) struct ScrollbarStates {
    entries: BTreeMap<ScrollKey, BarState>,
}

impl ScrollbarStates {
    pub(super) fn retain(&mut self, keep: impl Fn(&ScrollKey) -> bool) {
        self.entries.retain(|key, _| keep(key));
    }

    pub(super) fn set_hovered(&mut self, key: ScrollKey, hovered: bool, now: Instant) -> bool {
        let entry = self.entries.entry(key).or_default();
        let changed = entry.hovered != hovered;
        entry.hovered = hovered;
        entry.last_activity = Some(now);
        changed
    }

    pub(super) fn mark_activity(&mut self, key: ScrollKey, now: Instant) {
        let entry = self.entries.entry(key).or_default();
        entry.last_activity = Some(now);
    }

    /// Detect programmatic or wheel offset changes and update scrollbar activity timestamps.
    pub(super) fn observe_scroll_handles(
        &mut self,
        handles: &BTreeMap<ScrollKey, ScrollHandle>,
        now: Instant,
    ) {
        for (key, handle) in handles {
            let offset = handle.offset();
            let entry = self.entries.entry(key.clone()).or_default();
            if let Some(previous) = entry.last_offset {
                if previous != offset {
                    entry.last_activity = Some(now);
                }
            }
            entry.last_offset = Some(offset);
        }
    }

    /// Compute `(opacity, thumb_width)` for this frame using the shared motion runtime.
    pub(super) fn sample(
        &self,
        key: &ScrollKey,
        always_visible: bool,
        dragging: bool,
        motion: &MotionRuntime,
    ) -> (f32, f32) {
        let now = motion.now();
        let state = self.entries.get(key).copied().unwrap_or_default();
        let widened_target = if state.hovered || dragging {
            ACTIVE_THUMB_WIDTH
        } else {
            REST_THUMB_WIDTH
        };
        let thumb_width = motion.transition(
            format!("scrollbar-w:{key:?}"),
            widened_target,
            WIDEN_DURATION,
            Easing::EaseOutCubic,
        );

        if always_visible {
            return (1.0, thumb_width);
        }

        if state.hovered || dragging {
            let opacity = motion.transition_with_initial(
                format!("scrollbar-a:{key:?}"),
                0.0,
                1.0,
                FADE_IN_DURATION,
                Easing::EaseOutCubic,
            );
            return (opacity, thumb_width);
        }

        let Some(at) = state.last_activity else {
            return (0.0, thumb_width);
        };
        let idle = now.saturating_duration_since(at);
        if idle < IDLE_HOLD_DURATION {
            motion.request_frame();
            let opacity = motion.transition_with_initial(
                format!("scrollbar-a:{key:?}"),
                0.0,
                1.0,
                FADE_IN_DURATION,
                Easing::EaseOutCubic,
            );
            (opacity, thumb_width)
        } else if motion.reduce_motion() {
            (0.0, thumb_width)
        } else {
            let fade_elapsed = idle.saturating_sub(IDLE_HOLD_DURATION);
            if fade_elapsed >= FADE_OUT_DURATION {
                (0.0, thumb_width)
            } else {
                motion.request_frame();
                let t = (fade_elapsed.as_secs_f32() / FADE_OUT_DURATION.as_secs_f32())
                    .clamp(0.0, 1.0);
                let opacity = (1.0 - Easing::EaseInCubic.sample(t)).clamp(0.0, 1.0);
                (opacity, thumb_width)
            }
        }
    }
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
    hit: Bounds<Pixels>,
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
    thumb_thickness: f32,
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
    let thumb_cross = px(thumb_thickness.clamp(REST_THUMB_WIDTH, ACTIVE_THUMB_WIDTH));
    let inset = (cross - thumb_cross) / 2.0;
    let (track, thumb, hit) = match axis {
        Axis::Horizontal => {
            let before = if placement.left { corner } else { px(0.0) };
            let y = if placement.top {
                viewport.top() + px(TRACK_PADDING)
            } else {
                viewport.bottom() - px(TRACK_WIDTH)
            };
            let start = point(viewport.left() + px(TRACK_PADDING) + before, y);
            let track = Bounds::new(start, size(track_length, cross));
            let hit = Bounds::new(
                start + point(displacement, px(0.0)),
                size(thumb_length, cross),
            );
            let thumb = Bounds::new(
                start + point(displacement, inset),
                size(thumb_length, thumb_cross),
            );
            (track, thumb, hit)
        }
        Axis::Vertical => {
            let before = if placement.top { corner } else { px(0.0) };
            let x = if placement.left {
                viewport.left() + px(TRACK_PADDING)
            } else {
                viewport.right() - px(TRACK_WIDTH)
            };
            let start = point(x, viewport.top() + px(TRACK_PADDING) + before);
            let track = Bounds::new(start, size(cross, track_length));
            let hit = Bounds::new(
                start + point(px(0.0), displacement),
                size(cross, thumb_length),
            );
            let thumb = Bounds::new(
                start + point(inset, displacement),
                size(thumb_cross, thumb_length),
            );
            (track, thumb, hit)
        }
    };
    Some(Geometry {
        axis,
        track,
        thumb,
        hit,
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
    let always_visible = has_class(node, SCROLLBAR_ALWAYS_CLASS);
    let dragging = surface
        .scrollbar_drag
        .as_ref()
        .is_some_and(|drag| drag.key == key);
    let (opacity, thumb_width) =
        surface
            .scrollbar_states
            .sample(&key, always_visible, dragging, &surface.motion);
    let measure = handle.clone();
    let weak = cx.entity().downgrade();
    let paint_key = key.clone();
    let paint = canvas(
        move |bounds, _, _| {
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
                    .then(|| geometry(&measure, bounds, Axis::Horizontal, axes, corner, thumb_width))
                    .flatten(),
                axes.vertical
                    .then(|| geometry(&measure, first, Axis::Vertical, axes, corner, thumb_width))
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
                            thumb_width,
                        )
                    })
                    .flatten(),
            ]
        },
        move |_, bars, window, _| {
            for bar in bars.into_iter().flatten() {
                if opacity > 0.001 {
                    let track_color = gpui::rgba(0x8190_A85C);
                    let thumb_color = gpui::rgb(0x0052_6781);
                    window.paint_quad(fill(
                        bar.track,
                        track_color.alpha(track_color.a * opacity),
                    ));
                    window.paint_quad(fill(bar.thumb, thumb_color.alpha(opacity)));
                }
                let press = weak.clone();
                let movement = weak.clone();
                let release = weak.clone();
                let start_handle = handle.clone();
                let move_handle = handle.clone();
                let up_handle = handle.clone();
                let mut hit = bar.hit;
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
                            let now = cx.background_executor().now();
                            surface
                                .scrollbar_states
                                .mark_activity(start_key.clone(), now);
                            surface.divider_drag = None;
                            surface.scrollbar_drag = Some(Drag {
                                key: start_key.clone(),
                                axis: bar.axis,
                                origin: bar.axis.coordinate(event.position),
                                offset: bar.axis.coordinate(start_handle.offset()),
                            });
                            surface.focus_node(id, window, cx);
                            cx.notify();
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
                                let now = cx.background_executor().now();
                                surface
                                    .scrollbar_states
                                    .mark_activity(move_key.clone(), now);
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
                                let now = cx.background_executor().now();
                                surface.scrollbar_states.mark_activity(up_key.clone(), now);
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
    let hover_key = key.clone();
    let scroll_key = key.clone();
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
        .child(paint)
        .on_hover(cx.listener(move |surface, entered: &bool, _, cx| {
            let now = cx.background_executor().now();
            if surface
                .scrollbar_states
                .set_hovered(hover_key.clone(), *entered, now)
            {
                cx.notify();
            }
        }))
        .on_scroll(cx.listener(move |surface, _, _, cx| {
            let now = cx.background_executor().now();
            surface
                .scrollbar_states
                .mark_activity(scroll_key.clone(), now);
            cx.notify();
        }));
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
                        "escape" if stroke.modifiers.number_of_modifiers() == 0 => {
                            Some("key:escape")
                        }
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
                        if let Some((action, mut input)) =
                            super::find_node_id(surface.view.root(), id)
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
                        let now = cx.background_executor().now();
                        surface.scrollbar_states.mark_activity(key.clone(), now);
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
