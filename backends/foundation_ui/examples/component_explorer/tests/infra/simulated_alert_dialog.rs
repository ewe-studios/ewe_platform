//! Measure the mounted gallery and use pointer and keyboard input.
use crate::alert_dialog::protocol::{Gallery, Rect};
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use gpui::{point, Bounds, Modifiers, Pixels, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

fn bounds_of(area: Rect) -> Bounds<Pixels> {
    Bounds::new(
        point(px(area.x), px(area.y)),
        size(px(area.width), px(area.height)),
    )
}

pub(crate) struct DesktopAlertDialog(HeadlessDesktop);
impl DesktopAlertDialog {
    pub(crate) async fn open(server: bool) -> Self {
        // Open the public route in a fresh document before painting the gallery.
        let mut catalog = crate::simulated_owned_outcomes::FrameCatalog::setup(server).await;
        catalog.tap("catalog-components").await;
        catalog.tap("AlertDialog").await;
        let (view, core) = catalog.into_view();
        let mut app = HeadlessDesktop::open_with_launch(
            view,
            Some(core),
            size(px(1141.), px(2000.)),
            crate::native_theme().expect("Read the Explorer theme"),
            &crate::launch_assets(),
            !server,
        );
        app.set_reduce_motion(true);
        assert_eq!(app.surface_error(), None);
        Self(app)
    }
    fn settle(&mut self) {
        self.0.redraw();
        assert_eq!(self.0.surface_error(), None);
    }
}

impl Gallery for DesktopAlertDialog {
    fn resize(&mut self, width: f32, height: f32) {
        self.0.resize(size(px(width), px(height)));
        self.settle();
    }
    fn scroll(&mut self, x: f32, y: f32, delta: f32) {
        self.0.scroll_event(ScrollEvent {
            position: point(px(x), px(y)),
            delta: ScrollDelta::Pixels(point(px(0.), px(delta))),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        self.settle();
    }
    fn fill(&mut self, area: Rect, rgba: u32) -> bool {
        let bounds = bounds_of(area).scale(self.0.scale_factor());
        let color: gpui::Background = gpui::rgba(rgba).into();
        self.0
            .painted_quads()
            .iter()
            .any(|q| q.bounds == bounds && q.background == color)
    }
    fn top_border(&mut self, area: Rect, rgb: u32, width: f32) -> bool {
        let scale = self.0.scale_factor();
        let bounds = bounds_of(area).scale(scale);
        let color: gpui::Hsla = gpui::rgb(rgb).into();
        // The renderer masks a flat border to the visible strip.
        let mut strip = bounds;
        strip.size.height = gpui::ScaledPixels(width * scale);
        self.0.painted_quads().iter().any(|q| {
            q.bounds == bounds
                && q.content_mask.bounds == strip
                && q.background.as_solid() == Some(color)
        })
    }
    fn background_at(&mut self, x: f32, y: f32, rgba: u32) -> bool {
        let at = point(px(x), px(y)).scale(self.0.scale_factor());
        let color: gpui::Hsla = gpui::rgba(rgba).into();
        self.0.painted_quads().iter().rev().find_map(|q| {
            if q.bounds.contains(&at) && q.content_mask.bounds.contains(&at) {
                q.background.as_solid().filter(|c| c.a > 0.)
            } else {
                None
            }
        }) == Some(color)
    }
    fn bounds(&self, id: &str) -> Option<Rect> {
        let b = self.0.named_bounds(id)?;
        Some(Rect {
            x: b.left().into(),
            y: b.top().into(),
            width: b.size.width.into(),
            height: b.size.height.into(),
        })
    }
    fn text(&mut self, id: &str) -> Option<String> {
        self.0.named_text(id)
    }
    fn color(&mut self, id: &str) -> String {
        self.0
            .named_text_color(id)
            .unwrap_or_else(|| panic!("Read color of {id}"))
            .to_ascii_uppercase()
    }
    fn icon(&self, id: &str) -> String {
        let source = self
            .0
            .image_source(id)
            .unwrap_or_else(|| panic!("Read image {id}"));
        source.rsplit('/').next().unwrap().to_owned()
    }
    fn click(&mut self, id: &str) {
        let point = self
            .0
            .named_bounds(id)
            .unwrap_or_else(|| panic!("Click {id}"))
            .center();
        self.0.pointer_press(point);
        self.0.pointer_release(point);
        self.settle();
    }
    fn key(&mut self, key: &str) {
        self.0.press_key(key);
        self.settle();
    }
    fn focus_control(&mut self, id: &str) {
        assert!(self.0.focus_named(id), "Set focus on {id}");
        self.settle();
    }
    fn focus(&mut self) -> String {
        self.0.focused_name().expect("Read the focused control")
    }
}
