//! Drive the Skeleton gallery through `HeadlessDesktop` in local and signed server modes.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{Input, Rect, SkeletonPanel};

pub(super) struct SimulatedSkeleton<const SERVER: bool>(DesktopSkeleton);

pub(super) struct DesktopSkeleton {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedSkeleton<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1399.)));
        Self(DesktopSkeleton { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopSkeleton {
        &mut self.0
    }
}

impl SkeletonPanel for DesktopSkeleton {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenSkeleton => self.app.enter_named("Skeleton"),
            Input::Resize(w, h) => {
                self.app.resize(size(px(w), px(h)));
                true
            }
            Input::SetReducedMotion(reduced) => {
                self.app.set_reduce_motion(reduced);
                true
            }
            Input::AdvanceMs(ms) => {
                self.app.advance_animation(Duration::from_millis(ms));
                true
            }
            Input::ClickShape(name) => {
                if let Some(bounds) = self.app.named_bounds(name) {
                    let center = bounds.center();
                    self.app.pointer_press(center);
                    self.app.pointer_release(center);
                    true
                } else {
                    false
                }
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

    fn fill_alpha(&mut self, name: &str) -> impl Future<Output = Option<f32>> {
        let Some(bounds) = self.app.named_bounds(name) else {
            return ready(None);
        };
        let scaled = bounds.scale(self.app.scale_factor());
        let alpha = self
            .app
            .painted_quads()
            .into_iter()
            .rev()
            .find(|quad| quad.bounds == scaled)
            .and_then(|quad| quad.background.as_solid())
            .map(|hsla| hsla.a);
        ready(alpha)
    }

    fn focused_name(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.app.focused_name())
    }

    fn control_count(&mut self) -> impl Future<Output = usize> {
        ready(
            self.app
                .displayed_controls("skeleton-text-frame")
                .len()
                + self.app.displayed_controls("skeleton-card-frame").len(),
        )
    }
}
