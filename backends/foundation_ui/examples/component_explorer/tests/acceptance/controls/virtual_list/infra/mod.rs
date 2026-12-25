//! Drive the `VirtualList` gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

use super::protocol::{Input, Rect, VirtualListPanel};

const WIDTH: f32 = 1141.0;
const HEIGHT: f32 = 1399.0;

pub(super) struct SimulatedVirtualList<const SERVER: bool>(DesktopVirtualList);

pub(super) struct DesktopVirtualList {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedVirtualList<SERVER> {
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
        Self(DesktopVirtualList { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopVirtualList {
        &mut self.0
    }
}

fn settle_frames(app: &mut HeadlessDesktop) {
    for _ in 0..4 {
        app.redraw();
    }
}

impl VirtualListPanel for DesktopVirtualList {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenBeforeLayout => self.app.invoke_named("VirtualList"),
            Input::SettleLayout => {
                settle_frames(&mut self.app);
                true
            }
            Input::Click(name) => {
                if let Some(bounds) = self.app.named_bounds(name) {
                    let center = bounds.center();
                    self.app.pointer_press(center);
                    self.app.pointer_release(center);
                    settle_frames(&mut self.app);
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
                    settle_frames(&mut self.app);
                    true
                } else {
                    false
                }
            }
            Input::ScrollToEnd(name) => {
                self.app.scroll_to_offset(name, px(-100_000_000.0));
                settle_frames(&mut self.app);
                true
            }
            Input::ScrollRightEnd(name) => {
                if let Some(bounds) = self.app.named_bounds(name) {
                    for _ in 0..20 {
                        self.app.scroll_event(ScrollEvent {
                            position: bounds.center(),
                            delta: ScrollDelta::Pixels(point(px(-1500.0), px(0.0))),
                            modifiers: Modifiers::default(),
                            touch_phase: TouchPhase::Moved,
                            source: ScrollSource::Pointer,
                        });
                    }
                    settle_frames(&mut self.app);
                    true
                } else {
                    false
                }
            }
        };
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

    fn vertical_offset(&mut self, name: &str) -> impl Future<Output = f32> {
        ready(
            self.app
                .vertical_scroll_offset(name)
                .map_or(0.0, f32::from),
        )
    }
}
