//! Drive the `GroupBox` gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{GroupBoxPanel, Input, Rect};

pub(super) struct SimulatedGroupBox<const SERVER: bool>(DesktopGroupBox);

pub(super) struct DesktopGroupBox {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedGroupBox<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1600.)));
        Self(DesktopGroupBox { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopGroupBox {
        &mut self.0
    }
}

impl GroupBoxPanel for DesktopGroupBox {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenGroupBox => self.app.enter_named("GroupBox"),
            Input::Enter(name) => self.app.enter_named(name),
            Input::Focus(name) => self.app.focus_named(name),
            Input::PressKey(key) => {
                self.app.press_key(key);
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

    fn checked(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(
            self.app
                .selected_flag(name)
                .or_else(|| self.app.checked_flag(name)),
        )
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

    fn is_dark(&mut self) -> impl Future<Output = bool> {
        ready(self.app.is_dark())
    }

    fn modal_open(&mut self) -> impl Future<Output = bool> {
        let open = self.app.current_accessibility_tree().is_some_and(|tree| {
            serde_json::from_str::<serde_json::Value>(&tree).is_ok_and(|json| {
                json["nodes"]
                    .as_object()
                    .is_some_and(|nodes| nodes.values().any(|node| node["aria"]["role"] == "Dialog"))
            })
        });
        ready(open)
    }
}
