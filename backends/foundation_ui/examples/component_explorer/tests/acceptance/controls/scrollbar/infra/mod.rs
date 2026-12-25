//! Drive the `Scrollbar` gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

use super::protocol::{Axis, Input, Rect, ScrollbarPanel};

const WIDTH: f32 = 1141.0;
const HEIGHT: f32 = 1399.0;

pub(super) struct SimulatedScrollbar<const SERVER: bool>(DesktopScrollbar);

pub(super) struct DesktopScrollbar {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedScrollbar<SERVER> {
    pub(super) async fn setup() -> Self {
        let (view, core) = crate::catalog(SERVER).await;
        let mut app = HeadlessDesktop::open_with_launch_and_platform_text(
            view,
            Some(core),
            size(px(WIDTH), px(HEIGHT)),
            crate::native_theme().expect("Load desktop styles"),
            &crate::launch_assets(),
            !SERVER,
        );
        app.set_reduce_motion(true);
        app.redraw();
        Self(DesktopScrollbar { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopScrollbar {
        &mut self.0
    }
}

fn settle(app: &mut HeadlessDesktop) {
    for _ in 0..4 {
        app.redraw();
    }
}

fn track_quad(app: &mut HeadlessDesktop, viewport: &str, axis: Axis) -> Option<Rect> {
    let bounds = app.named_bounds(viewport)?;
    let scale = app.scale_factor();
    let area = bounds.scale(scale);
    let mut best: Option<Rect> = None;
    for quad in app.painted_quads() {
        if !area.intersects(&quad.bounds) {
            continue;
        }
        let left = quad.bounds.left().0 / scale;
        let top = quad.bounds.top().0 / scale;
        let width = quad.bounds.size.width.0 / scale;
        let height = quad.bounds.size.height.0 / scale;
        let matches = match axis {
            Axis::Vertical => (4.0..=22.0).contains(&width) && height >= 40.0,
            Axis::Horizontal => (4.0..=22.0).contains(&height) && width >= 40.0,
        };
        if !matches {
            continue;
        }
        // Pick the outer track quad over any narrower thumb quad inside it.
        if best.is_none_or(|prev| width * height > prev.width * prev.height) {
            best = Some(Rect {
                left,
                top,
                width,
                height,
            });
        }
    }
    best
}

fn thumb_quad(app: &mut HeadlessDesktop, viewport: &str, axis: Axis) -> Option<Rect> {
    let bounds = app.named_bounds(viewport)?;
    let scale = app.scale_factor();
    let area = bounds.scale(scale);
    let mut best: Option<Rect> = None;
    for quad in app.painted_quads() {
        if !area.intersects(&quad.bounds) {
            continue;
        }
        let left = quad.bounds.left().0 / scale;
        let top = quad.bounds.top().0 / scale;
        let width = quad.bounds.size.width.0 / scale;
        let height = quad.bounds.size.height.0 / scale;
        let matches = match axis {
            Axis::Vertical => (4.0..=22.0).contains(&width) && height >= 16.0,
            Axis::Horizontal => (4.0..=22.0).contains(&height) && width >= 16.0,
        };
        if !matches {
            continue;
        }
        if best.is_none_or(|prev| width * height < prev.width * prev.height) {
            best = Some(Rect {
                left,
                top,
                width,
                height,
            });
        }
    }
    best
}

impl ScrollbarPanel for DesktopScrollbar {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenScrollbar => self.app.enter_named("Scrollbar"),
            Input::Click(name) => {
                if let Some(bounds) = self.app.named_bounds(name) {
                    let center = bounds.center();
                    self.app.pointer_press(center);
                    self.app.pointer_release(center);
                    settle(&mut self.app);
                    true
                } else {
                    false
                }
            }
            Input::Hover(name) => {
                if let Some(bounds) = self.app.named_bounds(name) {
                    self.app.pointer_hover(bounds.center());
                    settle(&mut self.app);
                    true
                } else {
                    false
                }
            }
            Input::ScrollToEnd(name) => {
                self.app.scroll_to_offset(name, px(-100_000_000.0));
                settle(&mut self.app);
                true
            }
            Input::ScrollRightEnd(name) => {
                if let Some(bounds) = self.app.named_bounds(name) {
                    for _ in 0..25 {
                        self.app.scroll_event(ScrollEvent {
                            position: bounds.center(),
                            delta: ScrollDelta::Pixels(point(px(-600.0), px(0.0))),
                            modifiers: Modifiers::default(),
                            touch_phase: TouchPhase::Moved,
                            source: ScrollSource::Pointer,
                        });
                    }
                    settle(&mut self.app);
                    true
                } else {
                    false
                }
            }
            Input::Wheel(name, dx, dy) => {
                if let Some(bounds) = self.app.named_bounds(name) {
                    self.app.scroll_event(ScrollEvent {
                        position: bounds.center(),
                        delta: ScrollDelta::Pixels(point(px(dx), px(dy))),
                        modifiers: Modifiers::default(),
                        touch_phase: TouchPhase::Moved,
                        source: ScrollSource::Pointer,
                    });
                    settle(&mut self.app);
                    true
                } else {
                    false
                }
            }
            Input::DragThumb(viewport, axis, delta) => {
                if thumb_quad(&mut self.app, viewport, axis).is_none() {
                    if let Some(bounds) = self.app.named_bounds(viewport) {
                        self.app.pointer_hover(bounds.center());
                        settle(&mut self.app);
                    }
                }
                if let Some(thumb) = thumb_quad(&mut self.app, viewport, axis) {
                    let start = point(
                        px(thumb.left + thumb.width * 0.5),
                        px(thumb.top + thumb.height * 0.5),
                    );
                    let end = match axis {
                        Axis::Vertical => point(start.x, start.y + px(delta)),
                        Axis::Horizontal => point(start.x + px(delta), start.y),
                    };
                    self.app.pointer_hover(start);
                    self.app.pointer_press(start);
                    self.app.pointer_drag(end);
                    self.app.pointer_release(end);
                    settle(&mut self.app);
                    true
                } else {
                    false
                }
            }
        };
        settle(&mut self.app);
        ready(ok)
    }

    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(
            self.app
                .named_text(name)
                .or_else(|| self.app.hidden_text(name)),
        )
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.app.named_bounds(name).is_some())
    }

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        ready(self.app.named_bounds(name).map(|b| Rect {
            left: f32::from(b.left()),
            top: f32::from(b.top()),
            width: f32::from(b.size.width),
            height: f32::from(b.size.height),
        }))
    }

    fn checked_flag(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(
            self.app
                .named_bounds(name)
                .map(|_| self.app.named_bounds(&format!("{name}-check")).is_some()),
        )
    }

    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.image_source(name))
    }

    fn vertical_offset(&mut self, name: &str) -> impl Future<Output = f32> {
        ready(
            self.app
                .vertical_scroll_offset(name)
                .map_or(0.0, f32::from),
        )
    }

    fn row_left(&mut self, name: &str) -> impl Future<Output = Option<f32>> {
        ready(self.app.named_bounds(name).map(|b| f32::from(b.left())))
    }

    fn track_edge(&mut self, viewport: &str, axis: Axis) -> impl Future<Output = Option<Rect>> {
        ready(track_quad(&mut self.app, viewport, axis))
    }
}
