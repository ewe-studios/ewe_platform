//! Drive the `LiveRegion` gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{Input, LiveRegionPanel, Priority, Rect};

pub(super) struct SimulatedLiveRegion<const SERVER: bool>(DesktopLiveRegion);

pub(super) struct DesktopLiveRegion {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedLiveRegion<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1399.)));
        Self(DesktopLiveRegion { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopLiveRegion {
        &mut self.0
    }
}

impl LiveRegionPanel for DesktopLiveRegion {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenLiveRegion => self.app.enter_named("LiveRegion"),
            Input::Focus(name) => self.app.focus_named(name),
            Input::ActivateKeyboard(name) => {
                if self.app.focus_named(name) {
                    self.app.press_key("enter");
                    true
                } else {
                    false
                }
            }
            Input::ActivatePointer(name) => {
                if let Some(bounds) = self.app.named_bounds(name) {
                    let center = bounds.center();
                    self.app.pointer_press(center);
                    self.app.pointer_release(center);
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

    fn focused(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.app.focused_name().as_deref() == Some(name))
    }

    fn priority(&mut self, name: &str) -> impl Future<Output = Option<Priority>> {
        ready(
            match format!("{:?}", self.app.live_priority(name)).as_str() {
                "Some(Polite)" => Some(Priority::Polite),
                "Some(Assertive)" => Some(Priority::Assertive),
                _ => None,
            },
        )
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
