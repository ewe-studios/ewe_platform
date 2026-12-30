//! Drive the `InputGroup` gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{Input, InputGroupPanel, Rect};

pub(super) struct SimulatedInputGroup<const SERVER: bool>(DesktopInputGroup);

pub(super) struct DesktopInputGroup {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedInputGroup<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(6400.)));
        Self(DesktopInputGroup { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopInputGroup {
        &mut self.0
    }
}

fn replace_draft(app: &mut HeadlessDesktop, id: &str, text: &str) -> bool {
    if !app.focus_named(id) {
        return false;
    }
    let existing = app.draft_value(id).map_or(0, |value| value.chars().count());
    for _ in 0..existing {
        app.press_key("backspace");
    }
    for ch in text.chars() {
        app.press_key(&ch.to_string());
    }
    true
}

impl InputGroupPanel for DesktopInputGroup {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenInputGroup => self.app.enter_named("InputGroup"),
            Input::TypeInto(id, text) => replace_draft(&mut self.app, id, text),
            Input::Submit(id, text) => {
                if !replace_draft(&mut self.app, id, text) {
                    return ready(false);
                }
                self.app.press_key("enter");
                true
            }
            Input::Click(id) => self.app.enter_named(id),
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

    fn draft(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.draft_value(name))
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

    fn focused(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.app.focused_name())
    }

    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.image_source(name))
    }

    fn clipboard(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.app.clipboard_text())
    }

    fn border_color(&mut self, name: &str) -> impl Future<Output = Option<[f32; 4]>> {
        let Some(bounds) = self.app.named_bounds(name) else {
            return ready(None);
        };
        let scale = self.app.scale_factor();
        let target = bounds.scale(scale);
        let quad = self.app.painted_quads().into_iter().find(|quad| {
            (quad.bounds.origin.x.0 - target.origin.x.0).abs() <= 2.0
                && (quad.bounds.origin.y.0 - target.origin.y.0).abs() <= 2.0
                && (quad.bounds.size.width.0 - target.size.width.0).abs() <= 2.0
                && (quad.bounds.size.height.0 - target.size.height.0).abs() <= 2.0
                && quad.border_widths.top.0 > 0.0
        });
        ready(quad.map(|q| {
            let rgba = q.border_color.to_rgb();
            [rgba.r, rgba.g, rgba.b, rgba.a]
        }))
    }
}
