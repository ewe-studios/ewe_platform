//! Drive the Speech gallery through `HeadlessDesktop` in local and signed server modes.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{Input, Rect, SpeechPanel};

pub(super) struct SimulatedSpeech<const SERVER: bool>(DesktopSpeech);

pub(super) struct DesktopSpeech {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedSpeech<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1399.)));
        Self(DesktopSpeech { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopSpeech {
        &mut self.0
    }
}

impl SpeechPanel for DesktopSpeech {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenSpeech => self.app.enter_named("Speech"),
            Input::Enter(name) => self.app.enter_named(name),
            Input::Focus(name) => self.app.focus_named(name),
            Input::Hover(name) => {
                if let Some(bounds) = self.app.named_bounds(name) {
                    self.app.pointer_hover(bounds.center());
                    true
                } else {
                    false
                }
            }
            Input::TypeText(name, text) => {
                if self.app.focus_named(name) {
                    for ch in text.chars() {
                        if ch == ' ' {
                            self.app.press_key("space");
                        } else {
                            self.app.press_key(&ch.to_string());
                        }
                    }
                    true
                } else {
                    false
                }
            }
            Input::PressKey(key) => {
                self.app.press_key(key);
                true
            }
            Input::AdvanceMs(ms) => {
                self.app.advance_animation(Duration::from_millis(ms));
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

    fn draft(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.draft_value(name))
    }

    fn placeholder(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.named_input_placeholder(name))
    }

    fn enabled(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(self.app.named_enabled(name))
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

    fn accessibility_tree(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.app.current_accessibility_tree())
    }
}
