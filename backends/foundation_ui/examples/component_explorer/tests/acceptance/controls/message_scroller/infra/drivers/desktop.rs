use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::super::super::protocol::{Input, MessageScrollerPanel, Rect};
use crate::simulated_message_samples::open;

pub(crate) struct DesktopMessageScroller(HeadlessDesktop);

impl DesktopMessageScroller {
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

impl MessageScrollerPanel for DesktopMessageScroller {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenMessageScroller => {
                let ok = self.0.enter_named("MessageScroller");
                self.0.redraw();
                self.0.redraw();
                ok
            }
            Input::Click(name) => {
                self.reveal(name);
                self.0.enter_named(name)
            }
            Input::Hover(name) => {
                self.reveal(name);
                if let Some(bounds) = self.0.named_bounds(name) {
                    self.0.pointer_hover(bounds.center());
                    true
                } else {
                    false
                }
            }
            Input::ScrollTo(name, offset) => {
                self.reveal(name);
                self.0.scroll_to_offset(name, px(offset));
                self.0.redraw();
                true
            }
            Input::TypeInto(name, keys) => {
                self.reveal(name);
                crate::type_into(&mut self.0, name, keys);
                true
            }
            Input::TypeDraft(name, keys) => {
                self.reveal(name);
                if !self.0.focus_named(name) {
                    return ready(false);
                }
                for key in keys.chars() {
                    if key == ' ' {
                        self.0.press_key("space");
                    } else {
                        self.0.press_key(&key.to_string());
                    }
                }
                true
            }
            Input::AdvanceMs(ms) => {
                self.0.advance_animation(Duration::from_millis(ms));
                self.0.redraw();
                true
            }
            Input::Redraw => {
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

    fn enabled(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(self.0.named_enabled(name))
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.0.named_bounds(name).is_some())
    }

    fn draft(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.0.draft_value(name))
    }

    fn scroll_offset(&mut self, name: &str) -> impl Future<Output = Option<f32>> {
        ready(self.0.vertical_scroll_offset(name).map(f32::from))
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

    fn has_scrollbar(&mut self, name: &str) -> impl Future<Output = bool> {
        let Some(bounds) = self.0.named_bounds(name) else {
            return ready(false);
        };
        let scale = self.0.scale_factor();
        let right_track = f32::from(bounds.right()) - 14.0;
        let quads = self.0.painted_quads();
        let has_track = quads.iter().any(|quad| {
            let left = quad.bounds.left().0 / scale;
            let right = quad.bounds.right().0 / scale;
            let top = quad.bounds.top().0 / scale;
            let bottom = quad.bounds.bottom().0 / scale;
            let width = quad.bounds.size.width.0 / scale;
            let height = quad.bounds.size.height.0 / scale;
            left >= right_track
                && right <= f32::from(bounds.right())
                && top >= f32::from(bounds.top())
                && bottom <= f32::from(bounds.bottom())
                && width <= 14.0
                && height >= 18.0
                && !quad.background.is_transparent()
        });
        ready(has_track)
    }
}
