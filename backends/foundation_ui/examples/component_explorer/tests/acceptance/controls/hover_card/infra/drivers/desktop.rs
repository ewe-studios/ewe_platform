use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_ui_native::desktop::{point, px, size, HeadlessDesktop};
use gpui::{ScrollDelta, ScrollEvent};

use super::super::super::protocol::{HoverCardPanel, Input, Rect};
use crate::simulated_message_samples::open;

pub(crate) struct DesktopHoverCard(HeadlessDesktop);

impl DesktopHoverCard {
    pub(crate) async fn open(server: bool) -> Self {
        let mut host = open(server).await;
        host.resize(size(px(1141.), px(1399.)));
        Self(host)
    }

    fn reveal(&mut self, name: &str) {
        if let Some(bounds) = self.0.named_bounds(name) {
            if let Some(view) = self.0.named_bounds("panel-detail-scroll") {
                if !view.contains(&bounds.center()) {
                    if let Some(current) = self.0.vertical_scroll_offset("panel-detail-scroll") {
                        self.0.scroll_to_offset(
                            "panel-detail-scroll",
                            current + view.center().y - bounds.center().y,
                        );
                    }
                }
            }
        }
    }
}

impl HoverCardPanel for DesktopHoverCard {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenHoverCard => self.0.enter_named("HoverCard"),
            Input::Hover(name) => {
                self.reveal(name);
                if let Some(bounds) = self.0.named_bounds(name) {
                    self.0.pointer_hover(bounds.center());
                    true
                } else {
                    false
                }
            }
            Input::HoverAway => {
                if let Some(bounds) = self.0.named_bounds("panel-title") {
                    self.0.pointer_hover(bounds.center());
                } else {
                    self.0.pointer_hover(point(px(10.), px(10.)));
                }
                true
            }
            Input::AdvanceMs(ms) => {
                self.0.advance_animation(Duration::from_millis(ms));
                self.0.redraw();
                true
            }
            Input::ScrollInside(name, dy) => {
                if let Some(bounds) = self.0.named_bounds(name) {
                    self.0.pointer_hover(bounds.center());
                    self.0.scroll_event(ScrollEvent {
                        position: bounds.center(),
                        delta: ScrollDelta::Pixels(point(px(0.), px(dy))),
                        ..Default::default()
                    });
                    true
                } else {
                    false
                }
            }
        };
        self.0.redraw();
        ready(ok)
    }

    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(
            self.0
                .named_text(name)
                .or_else(|| self.0.hidden_text(name)),
        )
    }

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        ready(self.0.named_bounds(name).map(|b| Rect {
            left: f32::from(b.left()),
            top: f32::from(b.top()),
            width: f32::from(b.size.width),
            height: f32::from(b.size.height),
        }))
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.0.named_bounds(name).is_some())
    }

    fn scroll_offset(&mut self, name: &str) -> impl Future<Output = Option<f32>> {
        ready(self.0.vertical_scroll_offset(name).map(f32::from))
    }

    fn image_end(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(
            self.0
                .resolved_image_path(name)
                .map(|path| path.to_string_lossy().into_owned()),
        )
    }
}
