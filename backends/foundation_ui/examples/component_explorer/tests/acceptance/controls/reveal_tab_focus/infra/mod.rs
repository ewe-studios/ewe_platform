//! Drive the `Reveal Tab Focus` gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{point, px, size, HeadlessDesktop};
use gpui::{ScrollDelta, ScrollEvent};

use super::protocol::{Input, Rect, RevealTabFocusPanel};

pub(super) struct SimulatedRevealTabFocus<const SERVER: bool>(DesktopRevealTabFocus);

pub(super) struct DesktopRevealTabFocus {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedRevealTabFocus<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1399.)));
        Self(DesktopRevealTabFocus { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopRevealTabFocus {
        &mut self.0
    }
}

impl RevealTabFocusPanel for DesktopRevealTabFocus {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenRevealTabFocus => self.app.enter_named("RevealTabFocus"),
            Input::Focus(name) => self.app.focus_named(name),
            Input::PressKey(key) => {
                self.app.press_key(key);
                true
            }
            Input::TypeText(text) => {
                for ch in text.chars() {
                    if ch == ' ' {
                        self.app.press_key("space");
                    } else {
                        self.app.press_key(&ch.to_string());
                    }
                }
                true
            }
            Input::ScrollInnerDown => {
                if let Some(bounds) = self.app.named_bounds("reveal-tab-focus-inner") {
                    self.app.scroll_event(ScrollEvent {
                        position: bounds.center(),
                        delta: ScrollDelta::Pixels(point(px(0.), px(-280.))),
                        ..Default::default()
                    });
                    true
                } else {
                    false
                }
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

    fn placeholder(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.named_input_placeholder(name))
    }

    fn draft(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.draft_value(name))
    }

    fn focused(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.app.focused_name())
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

    fn row_visible(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.app.focus_row_is_visible(name))
    }
}
