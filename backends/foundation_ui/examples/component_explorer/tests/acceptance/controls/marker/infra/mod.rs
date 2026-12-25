//! Drive the `Marker` gallery through `HeadlessDesktop` in local and signed server modes.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{Input, MarkerPanel, Rect, Sweep};

#[derive(serde::Deserialize)]
struct GradientPaint {
    colors: [gpui::LinearColorStop; 2],
}

pub(super) struct SimulatedMarker<const SERVER: bool>(DesktopMarker);

pub(super) struct DesktopMarker {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedMarker<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.set_reduce_motion(false);
        app.resize(size(px(1141.), px(3200.)));
        Self(DesktopMarker { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopMarker {
        &mut self.0
    }
}

fn reveal(app: &mut HeadlessDesktop, name: &str) {
    let Some(bounds) = app.named_bounds(name) else {
        return;
    };
    let Some(view) = app.named_bounds("panel-detail-scroll") else {
        return;
    };
    if bounds.top() >= view.top() && bounds.bottom() <= view.bottom() {
        return;
    }
    if let Some(current) = app.vertical_scroll_offset("panel-detail-scroll") {
        app.scroll_to_offset(
            "panel-detail-scroll",
            current + view.center().y - bounds.center().y,
        );
        app.redraw();
    }
}

impl MarkerPanel for DesktopMarker {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenMarker => self.app.enter_named("Marker"),
            Input::Click(name) => self.app.enter_named(name),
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

    fn color(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.named_text_color(name))
    }

    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.image_source(name))
    }

    fn sweep(&mut self, name: &str) -> impl Future<Output = Option<Sweep>> {
        reveal(&mut self.app, name);
        let Some(bounds) = self.app.named_bounds(name) else {
            return ready(None);
        };
        let scale = self.app.scale_factor();
        let scaled = bounds.scale(scale);
        let found = self.app.painted_quads().into_iter().find_map(|quad| {
            if quad.background.as_solid().is_some() || quad.background.is_transparent() {
                return None;
            }
            if !quad.content_mask.bounds.intersects(&scaled)
                || quad.bounds.origin.y + gpui::ScaledPixels(1.0) < scaled.origin.y
                || quad.bounds.origin.y + quad.bounds.size.height
                    > scaled.origin.y + scaled.size.height + gpui::ScaledPixels(1.0)
            {
                return None;
            }
            let paint: GradientPaint =
                serde_json::from_value(serde_json::to_value(quad.background).ok()?).ok()?;
            let rgba: gpui::Rgba = paint.colors[1].color.into();
            Some(Sweep {
                bounds: Rect {
                    left: quad.bounds.origin.x.0 / scale,
                    top: quad.bounds.origin.y.0 / scale,
                    width: quad.bounds.size.width.0 / scale,
                    height: quad.bounds.size.height.0 / scale,
                },
                color: [rgba.r, rgba.g, rgba.b, rgba.a],
            })
        });
        ready(found)
    }

    fn take_link_requests(&mut self) -> impl Future<Output = Vec<String>> {
        ready(self.app.take_link_requests())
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
}
