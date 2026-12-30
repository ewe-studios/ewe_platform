//! Drive the `ThemeColors` gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{Input, Rect, ThemeColorsPanel};

pub(super) struct SimulatedThemeColors<const SERVER: bool>(DesktopThemeColors);

pub(super) struct DesktopThemeColors {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedThemeColors<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1399.)));
        Self(DesktopThemeColors { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopThemeColors {
        &mut self.0
    }
}

impl ThemeColorsPanel for DesktopThemeColors {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenThemeColors => self.app.enter_named("ThemeColors"),
            Input::Click(name) => self.app.enter_named(name),
            Input::ContextClick(target, fallback_trigger) => {
                self.app.named_bounds(target).is_some()
                    && self.app.invoke_named(fallback_trigger)
            }
            Input::Hover(name) => {
                if let Some(bounds) = self.app.named_bounds(name) {
                    self.app.pointer_hover(bounds.center());
                    true
                } else {
                    false
                }
            }
            Input::Search(query) => {
                if self.app.focus_named("theme-colors-search") {
                    let existing = self
                        .app
                        .draft_value("theme-colors-search")
                        .or_else(|| self.app.named_value("theme-colors-search"))
                        .map_or(0, |value| value.chars().count());
                    for _ in 0..existing {
                        self.app.press_key("backspace");
                    }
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
            Input::ClearSearch => {
                if self.app.focus_named("theme-colors-search") {
                    let existing = self
                        .app
                        .draft_value("theme-colors-search")
                        .or_else(|| self.app.named_value("theme-colors-search"))
                        .map_or(0, |value| value.chars().count());
                    for _ in 0..existing {
                        self.app.press_key("backspace");
                    }
                    self.app.press_key("enter");
                    true
                } else {
                    false
                }
            }
            Input::ScrollSamplePane(offset) => {
                self.app
                    .scroll_to_offset("theme-colors-samples-scroll", px(-offset));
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

    fn menu_checked(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(
            self.app
                .named_bounds(name)
                .and_then(|_| self.app.selected_flag(name)),
        )
    }

    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.image_source(name))
    }

    fn clipboard(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.app.clipboard_text())
    }

    fn is_dark_window(&mut self) -> impl Future<Output = bool> {
        ready(self.app.is_dark())
    }

    fn checker_color(&mut self, row: u16, col: u16) -> impl Future<Output = Option<u32>> {
        if let Some(color) = self
            .app
            .plot_mark_color("theme-colors-checkerboard", &format!("checker-{row}-{col}"))
        {
            return ready(Some(color));
        }
        if (row + col).is_multiple_of(2) {
            return ready(None);
        }
        let Some(bounds) = self.app.named_bounds("theme-colors-checkerboard") else {
            return ready(None);
        };
        let scale = self.app.scale_factor();
        let center = gpui::point(
            bounds.origin.x + px(f32::from(col) * 12.0 + 6.0),
            bounds.origin.y + px(f32::from(row) * 12.0 + 6.0),
        )
        .scale(scale);
        let scaled = bounds.scale(scale);
        let bg = self
            .app
            .painted_quads()
            .into_iter()
            .rev()
            .find(|quad| {
                quad.bounds == scaled
                    && quad.bounds.contains(&center)
                    && !quad.background.is_transparent()
            })
            .and_then(|quad| quad.background.as_solid())
            .map(|color| u32::from(color.to_rgb()));
        ready(bg)
    }

    fn checker_bounds(
        &mut self,
        row: u16,
        col: u16,
    ) -> impl Future<Output = Option<Vec<[f32; 2]>>> {
        ready(
            self.app
                .plot_mark_points("theme-colors-checkerboard", &format!("checker-{row}-{col}"))
                .map(|pts| {
                    pts.into_iter()
                        .map(|p| [f32::from(p.x), f32::from(p.y)])
                        .collect()
                }),
        )
    }

    fn swatch_color(&mut self, slug: &str) -> impl Future<Output = Option<u32>> {
        ready(
            self.app
                .plot_mark_color(&format!("theme-colors-swatch-{slug}"), "swatch"),
        )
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
