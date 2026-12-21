//! Send input to the simulated Explorer window.
use foundation_ui_native::desktop::{px, HeadlessDesktop};
use gpui::{point, Bounds, Modifiers, Pixels, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

pub(crate) struct Desktop(pub(crate) HeadlessDesktop);

impl Desktop {
    pub(crate) async fn open(server: bool) -> Self {
        let mut catalog = crate::simulated_owned_outcomes::FrameCatalog::setup(server).await;
        catalog.tap("catalog-components").await;
        catalog.tap("Carousel").await;
        let (view, core) = catalog.into_view();
        let mut app = HeadlessDesktop::open_with_launch(
            view,
            Some(core),
            gpui::size(px(1141.), px(1399.)),
            crate::native_theme().unwrap(),
            &crate::launch_assets(),
            !server,
        );
        app.set_reduce_motion(true);
        app.redraw();
        Self(app)
    }

    pub(crate) fn bounds(&self, name: &str) -> Bounds<Pixels> {
        self.0
            .named_bounds(name)
            .unwrap_or_else(|| panic!("Measure {name}"))
    }

    pub(crate) fn text(&mut self, name: &str) -> String {
        self.0
            .named_text(name)
            .unwrap_or_else(|| panic!("Read {name}"))
    }

    pub(crate) fn reveal(&mut self, name: &str) -> Bounds<Pixels> {
        let viewport = self.bounds("panel-detail-scroll");
        let item = self.bounds(name);
        if item.top() < viewport.top() || item.bottom() > viewport.bottom() {
            self.0.scroll_event(ScrollEvent {
                position: point(viewport.left() + px(8.), viewport.center().y),
                delta: ScrollDelta::Pixels(point(px(0.), viewport.center().y - item.center().y)),
                modifiers: Modifiers::default(),
                touch_phase: TouchPhase::Moved,
                source: ScrollSource::Pointer,
            });
            self.0.redraw();
        }
        let item = self.bounds(name);
        assert!(viewport.contains(&item.center()), "Scroll to {name}");
        item
    }
}
