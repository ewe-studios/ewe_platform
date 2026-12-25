//! Drive the `Separator` gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{Input, Rect, SeparatorPanel};

pub(super) struct SimulatedSeparator<const SERVER: bool>(DesktopSeparator);

pub(super) struct DesktopSeparator {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedSeparator<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1399.)));
        Self(DesktopSeparator { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopSeparator {
        &mut self.0
    }
}

impl SeparatorPanel for DesktopSeparator {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::Search(query) => {
                crate::type_into(&mut self.app, "component-search", query);
                true
            }
            Input::OpenSeparator => self.app.enter_named("Separator"),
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

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.app.named_bounds(name).is_some())
    }

    fn focus(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.app.focus_named(name))
    }

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        ready(self.app.named_bounds(name).map(|b| Rect {
            left: f32::from(b.left()),
            top: f32::from(b.top()),
            width: f32::from(b.size.width),
            height: f32::from(b.size.height),
        }))
    }

    fn painted_strokes_in(&mut self, rect: Rect) -> impl Future<Output = Vec<Rect>> {
        let scale = self.app.scale_factor();
        let quads = self
            .app
            .painted_quads()
            .into_iter()
            .filter_map(|quad| {
                let left = quad.bounds.origin.x.0 / scale;
                let top = quad.bounds.origin.y.0 / scale;
                let width = quad.bounds.size.width.0 / scale;
                let height = quad.bounds.size.height.0 / scale;
                let is_thin = height <= 2.0 || width <= 2.0;
                let overlaps = left + width > rect.left
                    && left < rect.right()
                    && top + height > rect.top
                    && top < rect.top + rect.height;
                (is_thin && overlaps).then_some(Rect {
                    left,
                    top,
                    width,
                    height,
                })
            })
            .collect();
        ready(quads)
    }

    fn has_reset_or_buttons(&mut self) -> impl Future<Output = bool> {
        ready(
            self.app
                .displayed_controls("separator-gallery")
                .into_iter()
                .any(|_| true),
        )
    }
}
