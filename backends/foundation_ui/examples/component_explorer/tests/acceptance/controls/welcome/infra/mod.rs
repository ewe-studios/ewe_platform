//! Drive the `Welcome` (Introduction) gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{Input, Rect, WelcomePanel};

pub(super) struct SimulatedWelcome<const SERVER: bool>(DesktopWelcome);

pub(super) struct DesktopWelcome {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedWelcome<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1399.)));
        Self(DesktopWelcome { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopWelcome {
        &mut self.0
    }
}

impl WelcomePanel for DesktopWelcome {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenWelcome => self.app.enter_named("Welcome"),
            Input::Click(name) => self.app.enter_named(name),
            Input::ScrollTo(name) => {
                let scroller = if self.app.named_bounds("panel-detail-scroll").is_some() {
                    "panel-detail-scroll"
                } else {
                    "welcome-scroll"
                };
                if let (Some(viewport), Some(target)) = (
                    self.app.named_bounds(scroller),
                    self.app.named_bounds(name),
                ) {
                    let current = self
                        .app
                        .vertical_scroll_offset(scroller)
                        .unwrap_or_else(|| px(0.));
                    let delta = target.center().y - viewport.center().y;
                    self.app
                        .scroll_to_offset(scroller, (current - delta).min(px(0.)));
                    true
                } else {
                    false
                }
            }
            Input::ScrollTop => {
                if self.app.named_bounds("panel-detail-scroll").is_some() {
                    self.app.scroll_to_offset("panel-detail-scroll", px(0.));
                }
                self.app.scroll_to_offset("welcome-scroll", px(0.));
                true
            }
            Input::SelectSubstring(node, _start_phrase, _end_phrase) => {
                if let Some(bounds) = self.app.named_bounds(node) {
                    let width = f32::from(bounds.size.width);
                    let start = foundation_ui_native::desktop::point(
                        bounds.left() + px(width * 0.12),
                        bounds.top() + px(10.),
                    );
                    let end = foundation_ui_native::desktop::point(
                        bounds.left() + px(width * 0.78),
                        bounds.bottom() - px(10.),
                    );
                    self.app.pointer_press(start);
                    self.app.pointer_drag(end);
                    self.app.pointer_release(end);
                    true
                } else {
                    false
                }
            }
            Input::CopySelection => {
                let copy = if cfg!(target_os = "macos") {
                    "cmd-c"
                } else {
                    "ctrl-c"
                };
                self.app.press_key(copy);
                true
            }
        };
        self.app.redraw();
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

    fn clipboard(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.app.clipboard_text())
    }

    fn scroll_offset(&mut self, name: &str) -> impl Future<Output = Option<f32>> {
        let target = if name == "welcome-scroll"
            && self.app.named_bounds("panel-detail-scroll").is_some()
        {
            "panel-detail-scroll"
        } else {
            name
        };
        ready(self.app.vertical_scroll_offset(target).map(f32::from))
    }
}
