use std::future::{ready, Future};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::super::super::protocol::{Input, MessagePanel, Rect};
use crate::simulated_message_samples;

pub(crate) struct DesktopMessage(HeadlessDesktop);

impl DesktopMessage {
    pub(crate) async fn open(server: bool) -> Self {
        let mut host = simulated_message_samples::open(server).await;
        host.resize(size(px(1141.), px(1399.)));
        Self(host)
    }
}

impl MessagePanel for DesktopMessage {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenMessage => self.0.enter_named("Message"),
            Input::Click(name) => {
                if let Some(bounds) = self.0.named_bounds(name) {
                    if let Some(view) = self.0.named_bounds("panel-detail-scroll") {
                        if !view.contains(&bounds.center()) {
                            self.0.scroll_to_offset(
                                "panel-detail-scroll",
                                view.center().y - bounds.center().y,
                            );
                        }
                    }
                    if let Some(updated) = self.0.named_bounds(name) {
                        self.0.pointer_click(updated.center());
                        true
                    } else {
                        false
                    }
                } else {
                    false
                }
            }
            Input::Focus(name) => {
                if let Some(bounds) = self.0.named_bounds(name) {
                    if let Some(view) = self.0.named_bounds("panel-detail-scroll") {
                        if !view.contains(&bounds.center()) {
                            self.0.scroll_to_offset(
                                "panel-detail-scroll",
                                view.center().y - bounds.center().y,
                            );
                        }
                    }
                }
                self.0.focus_named(name)
            }
            Input::Hover(name) => {
                if let Some(bounds) = self.0.named_bounds(name) {
                    if let Some(view) = self.0.named_bounds("panel-detail-scroll") {
                        if !view.contains(&bounds.center()) {
                            self.0.scroll_to_offset(
                                "panel-detail-scroll",
                                view.center().y - bounds.center().y,
                            );
                        }
                    }
                    if let Some(updated) = self.0.named_bounds(name) {
                        self.0.pointer_hover(updated.center());
                        true
                    } else {
                        false
                    }
                } else {
                    false
                }
            }
            Input::PressKey(key) => {
                self.0.press_key(key);
                true
            }
            Input::SeedClipboard(text) => {
                self.0.seed_clipboard(text);
                true
            }
        };
        self.0.redraw();
        ready(ok)
    }

    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.0.named_text(name).or_else(|| self.0.hidden_text(name)))
    }

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        ready(self.0.named_bounds(name).map(|b| Rect {
            left: f32::from(b.left()),
            top: f32::from(b.top()),
            height: f32::from(b.size.height),
        }))
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.0.named_bounds(name).is_some())
    }

    fn focused(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.0.focused_name())
    }

    fn clipboard(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.0.clipboard_text())
    }

    fn link_requests(&mut self) -> impl Future<Output = Vec<String>> {
        ready(self.0.take_link_requests())
    }

    fn action_count(&mut self) -> impl Future<Output = usize> {
        ready(self.0.action_count())
    }

    fn surface_error(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.0.surface_error())
    }
}
