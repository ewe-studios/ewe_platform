//! Drive the Spinner gallery through `HeadlessDesktop` in local and signed server modes.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{Input, PaintedSymbol, Rect, SizeChoice, SpinnerPanel};

pub(super) struct SimulatedSpinner<const SERVER: bool>(DesktopSpinner);

pub(super) struct DesktopSpinner {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedSpinner<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1399.)));
        Self(DesktopSpinner { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopSpinner {
        &mut self.0
    }
}

fn choice_id(choice: SizeChoice) -> &'static str {
    match choice {
        SizeChoice::XSmall => "spinner-size-xsmall",
        SizeChoice::Small => "spinner-size-small",
        SizeChoice::Medium => "spinner-size-medium",
        SizeChoice::Large => "spinner-size-large",
    }
}

impl SpinnerPanel for DesktopSpinner {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenSpinner => self.app.enter_named("Spinner"),
            Input::OpenSizeMenu => self.app.enter_named("spinner-size"),
            Input::SelectSize(choice) => self.app.enter_named(choice_id(choice)),
            Input::SetReducedMotion(reduced) => {
                self.app.set_reduce_motion(reduced);
                true
            }
            Input::AdvanceMs(ms) => {
                self.app.advance_animation(Duration::from_millis(ms));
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

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        ready(self.app.named_bounds(name).map(|b| Rect {
            left: f32::from(b.left()),
            top: f32::from(b.top()),
            width: f32::from(b.size.width),
            height: f32::from(b.size.height),
        }))
    }

    fn symbol(&mut self, name: &str) -> impl Future<Output = Option<PaintedSymbol>> {
        let Some(bounds) = self.app.named_bounds(name) else {
            return ready(None);
        };
        let target = bounds.scale(self.app.scale_factor()).center();
        let distance = |sprite: &gpui::MonochromeSprite| {
            let p = sprite.bounds.center();
            (target.x.0 - p.x.0).hypot(target.y.0 - p.y.0)
        };
        let Some(sprite) = self
            .app
            .painted_monochrome_sprites()
            .into_iter()
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
        else {
            return ready(None);
        };
        let center = sprite.bounds.center();
        let matrix = sprite.transformation.rotation_scale;
        let rgba: gpui::Rgba = sprite.color.into();
        ready(Some(PaintedSymbol {
            rotation: matrix[1][0].atan2(matrix[0][0]),
            center: [center.x.0, center.y.0],
            color: [rgba.r, rgba.g, rgba.b, rgba.a],
        }))
    }

    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.image_source(name))
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.app.named_bounds(name).is_some())
    }

    fn menu_checked(&mut self, choice: SizeChoice) -> impl Future<Output = Option<bool>> {
        ready(self.app.checked_flag(choice_id(choice)))
    }
}
