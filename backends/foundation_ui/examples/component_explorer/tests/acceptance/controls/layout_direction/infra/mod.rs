//! Drive the `LayoutDirection` gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{point, px, size, HeadlessDesktop};

use super::protocol::{Input, LayoutDirectionPanel, Rect};

pub(super) struct SimulatedLayoutDirection<const SERVER: bool>(DesktopLayoutDirection);

pub(super) struct DesktopLayoutDirection {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedLayoutDirection<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1399.)));
        Self(DesktopLayoutDirection { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopLayoutDirection {
        &mut self.0
    }
}

impl LayoutDirectionPanel for DesktopLayoutDirection {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenLayoutDirection => self.app.enter_named("LayoutDirection"),
            Input::Click(name) => self.app.enter_named(name),
            Input::Invoke(name) => self.app.invoke_named(name),
            Input::TypeReplace(name, text) => {
                if self.app.focus_named(name) {
                    let select_all = if cfg!(target_os = "macos") {
                        "cmd-a"
                    } else {
                        "ctrl-a"
                    };
                    self.app.press_key(select_all);
                    self.app.press_key("backspace");
                    for ch in text.chars() {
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
            Input::SetSlider(name, fraction) => {
                if let Some(bounds) = self.app.named_bounds(name) {
                    let x = f32::from(bounds.left())
                        + f32::from(bounds.size.width) * fraction.clamp(0.0, 1.0);
                    let target = point(px(x), bounds.center().y);
                    self.app.pointer_press(target);
                    self.app.pointer_release(target);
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

    fn selected(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(self.app.selected_flag(name))
    }

    fn checked(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(self.app.checked_flag(name))
    }

    fn focused(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.app.focused_name().as_deref() == Some(name))
    }

    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.image_source(name))
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.app.named_bounds(name).is_some())
    }

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        ready(self.app.named_bounds(name).map(|b| Rect {
            left: f32::from(b.left()),
            top: f32::from(b.top()),
            width: f32::from(b.size.width),
        }))
    }
}
