//! Read the rendered Attachment panel and send pointer events to its measured bounds.
use super::protocol::{Gallery, Rect};
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

pub(super) struct Desktop(HeadlessDesktop);
fn id(key: &str) -> String {
    match key {
        "title" | "description" => format!("panel-{key}"),
        "viewport" => "panel-detail-scroll".into(),
        _ => format!("attachment-{key}"),
    }
}
impl Desktop {
    pub(super) async fn open(server: bool) -> Self {
        Self::open_at_height(server, 900.).await
    }

    // Keep the title and lower cards visible together for pointer exit checks.
    pub(super) async fn open_at_height(server: bool, height: f32) -> Self {
        let mut catalog = crate::simulated_owned_outcomes::FrameCatalog::setup(server).await;
        catalog.tap("Attachment").await;
        let (view, core) = catalog.into_view();
        let mut app = HeadlessDesktop::open_with_launch_and_platform_text(
            view,
            Some(core),
            size(px(1141.), px(height)),
            crate::native_theme().expect("Read the Explorer theme"),
            &crate::launch_assets(),
            !server,
        );
        app.set_reduce_motion(false);
        assert_eq!(app.surface_error(), None);
        Self(app)
    }
}
impl Gallery for Desktop {
    fn value(&self, key: &str) -> Option<String> {
        self.0.named_value(&id(key))
    }
    fn text(&mut self, key: &str) -> Option<String> {
        self.0.named_text(&id(key))
    }
    fn image(&self, key: &str) -> Option<String> {
        self.0
            .image_source(&id(key))
            .map(|s| s.rsplit('/').next().unwrap().to_owned())
    }
    fn color(&mut self, key: &str) -> String {
        self.0
            .named_text_color(&id(key))
            .unwrap_or_else(|| panic!("Color of {key}"))
    }
    fn rect(&self, key: &str) -> Option<Rect> {
        let b = self.0.named_bounds(&id(key))?;
        Some(Rect {
            x: b.origin.x.into(),
            y: b.origin.y.into(),
            w: b.size.width.into(),
            h: b.size.height.into(),
        })
    }
    fn hover(&mut self, key: &str) {
        let b = self
            .0
            .named_bounds(&id(key))
            .unwrap_or_else(|| panic!("Hover {key}"));
        self.0.pointer_hover(b.center());
        self.0
            .advance_animation(std::time::Duration::from_millis(800));
    }
    fn click(&mut self, key: &str) {
        let p = self
            .0
            .named_bounds(&id(key))
            .unwrap_or_else(|| panic!("Click {key}"))
            .center();
        self.0.pointer_press(p);
        self.0.pointer_release(p);
        self.0.redraw();
        assert_eq!(self.0.surface_error(), None);
    }
    fn scroll(&mut self, key: &str, horizontal: bool) {
        let b = self
            .0
            .named_bounds(&id(key))
            .unwrap_or_else(|| panic!("Scroll {key}"));
        let delta = if horizontal {
            point(-b.size.width * 0.5, px(0.))
        } else {
            point(px(0.), -b.size.height * 0.65)
        };
        self.0.scroll_event(ScrollEvent {
            position: b.center(),
            delta: ScrollDelta::Pixels(delta),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        self.0.redraw();
        assert_eq!(self.0.surface_error(), None);
    }
    fn advance(&mut self) {
        self.0
            .advance_animation(std::time::Duration::from_millis(120));
    }
    fn paint(&mut self, key: &str) -> Vec<String> {
        let scale = self.0.scale_factor();
        let b = self
            .0
            .named_bounds(&id(key))
            .expect("Measure animated title")
            .scale(scale);
        self.0
            .painted_monochrome_sprites()
            .into_iter()
            .filter(|s| b.contains(&s.bounds.center()))
            .map(|s| format!("{:?} {:?} {:?}", s.bounds, s.content_mask.bounds, s.color))
            .collect()
    }
}
