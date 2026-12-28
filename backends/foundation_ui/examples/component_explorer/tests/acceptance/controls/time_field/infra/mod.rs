//! Drive the `TimeField` gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{Input, Rect, SizeChoice, TimeFieldPanel};

pub(super) struct SimulatedTimeField<const SERVER: bool>(DesktopTimeField);

pub(super) struct DesktopTimeField {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedTimeField<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1399.)));
        Self(DesktopTimeField { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopTimeField {
        &mut self.0
    }
}

fn choice_id(choice: SizeChoice) -> &'static str {
    match choice {
        SizeChoice::XSmall => "time-field-size-xsmall",
        SizeChoice::Small => "time-field-size-small",
        SizeChoice::Medium => "time-field-size-medium",
        SizeChoice::Large => "time-field-size-large",
    }
}

impl TimeFieldPanel for DesktopTimeField {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenTimeField => self.app.enter_named("TimeField"),
            Input::OpenSizeMenu => self.app.enter_named("time-field-size"),
            Input::SelectSize(choice) => self.app.enter_named(choice_id(choice)),
            Input::Focus(name) => self.app.focus_named(name),
            Input::Enter(name) => self.app.enter_named(name),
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

    fn enabled(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(self.app.named_enabled(name))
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

    fn menu_checked(&mut self, choice: SizeChoice) -> impl Future<Output = Option<bool>> {
        ready(self.app.checked_flag(choice_id(choice)))
    }
}
