//! Drive the Diff gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use num_traits::ToPrimitive;

use super::protocol::{DiffPanel, Input, Rect};

pub(super) struct SimulatedDiff<const SERVER: bool>(DesktopDiff);

pub(super) struct DesktopDiff {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedDiff<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1399.)));
        Self(DesktopDiff { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopDiff {
        &mut self.0
    }
}

impl DiffPanel for DesktopDiff {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenDiff => self.app.enter_named("Diff"),
            Input::Activate(target) => self.app.enter_named(target),
            Input::Focus(target) => self.app.focus_named(target),
            Input::Hover(target) => {
                if let Some(bounds) = self.app.named_bounds(target) {
                    self.app.pointer_hover(bounds.center());
                    true
                } else {
                    false
                }
            }
            Input::TypeSearch(query) => {
                assert!(self.app.focus_named("diff-search"));
                self.app.press_key("escape");
                if !query.is_empty() {
                    crate::type_into(&mut self.app, "diff-search", query);
                }
                true
            }
            Input::PressKey(key) => {
                self.app.press_key(key);
                true
            }
            Input::SelectRange(first, last) => {
                if let (Some(a), Some(b)) =
                    (self.app.named_bounds(first), self.app.named_bounds(last))
                {
                    let start = gpui::point(a.left() + px(1.), a.center().y);
                    let end = gpui::point(b.right() - px(1.), b.center().y);
                    self.app.pointer_press(start);
                    self.app.pointer_drag(end);
                    self.app.pointer_release(end);
                    true
                } else {
                    false
                }
            }
            Input::ToggleTheme => self.app.enter_named("catalog-theme"),
        };
        self.app.redraw();
        ready(ok)
    }

    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        if let Some(text) = self.app.named_text(name) {
            return ready(Some(text));
        }
        let descendants = self.app.displayed_descendants(name);
        if descendants.is_empty() {
            return ready(None);
        }
        let mut joined = String::new();
        for (child_id, parent_id) in descendants {
            if parent_id == name {
                if let Some(part) = self.app.named_text(&child_id) {
                    joined.push_str(&part);
                }
            }
        }
        ready((!joined.is_empty()).then_some(joined))
    }

    fn placeholder(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.named_input_placeholder(name))
    }

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        ready(self.app.named_bounds(name).map(|b| Rect {
            left: f32::from(b.left()),
            top: f32::from(b.top()),
            width: f32::from(b.size.width),
            height: f32::from(b.size.height),
        }))
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.app.named_bounds(name).is_some())
    }

    fn enabled(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(self.app.named_enabled(name))
    }

    fn selected(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(self.app.selected_flag(name))
    }

    fn checked(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(
            self.app
                .checked_flag(name)
                .or_else(|| self.app.selected_flag(name)),
        )
    }

    fn has_class(&mut self, name: &str, class: &str) -> impl Future<Output = bool> {
        if class == "diff-current" {
            return ready(self.app.named_bounds(&format!("{name}-current")).is_some());
        }
        ready(false)
    }

    fn fill_color(&mut self, name: &str) -> impl Future<Output = Option<[u8; 3]>> {
        let Some(bounds) = self.app.named_bounds(name) else {
            return ready(None);
        };
        let scaled = bounds.scale(self.app.scale_factor());
        let fill = self
            .app
            .painted_quads()
            .into_iter()
            .rev()
            .find(|quad| {
                quad.bounds == scaled
                    && quad
                        .background
                        .as_solid()
                        .is_some_and(|c| !c.is_transparent())
            })
            .and_then(|quad| quad.background.as_solid())
            .map(|color| {
                let rgba: gpui::Rgba = color.into();
                [rgba.r, rgba.g, rgba.b].map(|c| (c * 255.).round().to_u8().unwrap_or(0))
            });
        ready(fill)
    }

    fn clipboard(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.app.clipboard_text())
    }

    fn tooltip_label(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.named_text(name))
    }
}
