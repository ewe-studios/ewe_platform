//! Drive the `Label` gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{Input, LabelPanel, Rect};

pub(super) struct SimulatedLabel<const SERVER: bool>(DesktopLabel);

pub(super) struct DesktopLabel {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedLabel<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1399.)));
        Self(DesktopLabel { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopLabel {
        &mut self.0
    }
}

impl LabelPanel for DesktopLabel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenLabel => self.app.enter_named("Label"),
            Input::Click(name) => self.app.enter_named(name),
            Input::TypeQuery(query) => {
                if self.app.focus_named("label-query") {
                    let select_all = if cfg!(target_os = "macos") {
                        "cmd-a"
                    } else {
                        "ctrl-a"
                    };
                    self.app.press_key(select_all);
                    self.app.press_key("backspace");
                    for ch in query.chars() {
                        if ch == ' ' {
                            self.app.press_key("space");
                        } else {
                            self.app.press_key(&ch.to_string());
                        }
                    }
                    self.app.press_key("enter");
                    true
                } else {
                    false
                }
            }
            Input::ClearQueryWithEscape => {
                if self.app.focus_named("label-query") {
                    self.app.press_key("escape");
                    true
                } else {
                    false
                }
            }
            Input::Redraw => {
                self.app.redraw();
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

    fn value(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(
            self.app
                .draft_value(name)
                .or_else(|| self.app.named_value(name)),
        )
    }

    fn placeholder(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.named_input_placeholder(name))
    }

    fn checked(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(self.app.checked_flag(name))
    }

    fn bold_spans(&mut self, name: &str) -> impl Future<Output = Option<Vec<String>>> {
        ready(self.app.bold_spans(name))
    }

    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.image_source(name))
    }

    fn accessibility_tree(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.app.current_accessibility_tree())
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
}
