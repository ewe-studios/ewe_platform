use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_ui_native::desktop::{point, px, size, HeadlessDesktop};

use super::super::super::protocol::{Input, NotificationPanel, Rect};
use crate::simulated_message_samples::open;

pub(crate) struct DesktopNotification(HeadlessDesktop);

impl DesktopNotification {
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

impl NotificationPanel for DesktopNotification {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenNotification => self.0.enter_named("Notification"),
            Input::Click(name) => {
                self.reveal(name);
                self.0.enter_named(name)
            }
            Input::Invoke(name) => {
                self.reveal(name);
                self.0.invoke_named(name)
            }
            Input::Hover(name) => {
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
            width: f32::from(b.size.width),
            height: f32::from(b.size.height),
        }))
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.0.named_bounds(name).is_some())
    }

    fn focused(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.0.focused_name())
    }

    fn text_count(&mut self, needle: &str) -> impl Future<Output = usize> {
        fn count_matches(value: &serde_json::Value, needle: &str) -> usize {
            match value {
                serde_json::Value::Array(items) => {
                    items.iter().map(|item| count_matches(item, needle)).sum()
                }
                serde_json::Value::Object(map) => {
                    let here = map
                        .get("value")
                        .or_else(|| map.get("name"))
                        .and_then(|v| v.as_str())
                        .is_some_and(|s| s.contains(needle));
                    usize::from(here)
                        + map
                            .values()
                            .map(|v| count_matches(v, needle))
                            .sum::<usize>()
                }
                _ => 0,
            }
        }
        let count = self.0.current_accessibility_tree().map_or(0, |tree| {
            serde_json::from_str::<serde_json::Value>(&tree)
                .map_or(0, |value| count_matches(&value, needle))
        });
        ready(count)
    }

    fn button_fill_rgb(&mut self, name: &str) -> impl Future<Output = Option<[u8; 3]>> {
        let Some(bounds) = self.0.named_bounds(name) else {
            return ready(None);
        };
        let scale = self.0.scale_factor();
        let area = bounds.scale(scale);
        let quads = self.0.painted_quads();
        let rgb = quads.iter().rev().find_map(|quad| {
            if quad.bounds == area && !quad.background.is_transparent() {
                use num_traits::ToPrimitive;
                let c: gpui::Rgba = quad.background.as_solid()?.into();
                let byte = |v: f32| (v * 255.0).round().clamp(0.0, 255.0).to_u8().unwrap_or(0);
                Some([byte(c.r), byte(c.g), byte(c.b)])
            } else {
                None
            }
        });
        ready(rgb)
    }

    fn link_requests(&mut self) -> impl Future<Output = Vec<String>> {
        ready(self.0.take_link_requests())
    }
}
