//! Mount a fresh catalog, send desktop input, and report rendered values.
use crate::carousel::protocol::{Gallery, Icon, Item, Rect, Section};
use foundation_ui_native::desktop::{px, HeadlessDesktop};
use gpui::{point, Bounds, Pixels, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};
use std::time::Duration;

pub(in crate::carousel) struct Desktop(HeadlessDesktop);

impl Section {
    fn id(self) -> &'static str {
        match self {
            Self::Basic => "carousel-horizontal",
            Self::Custom => "carousel-custom-controls",
            Self::Multiple => "carousel-multiple",
            Self::Vertical => "carousel-vertical",
            Self::Looping => "carousel-looped",
            Self::Controlled => "carousel-controlled",
        }
    }
}
impl Item {
    fn name(self) -> String {
        match self {
            Self::Catalog => "component-results-scroll".into(),
            Self::Carousel => "Carousel".into(),
            Self::CardTitle => "gallery-title-Carousel".into(),
            Self::Title => "panel-title".into(),
            Self::Intro => "panel-description".into(),
            Self::Size => "story-size".into(),
            Self::Option(size) => format!("carousel-size-{}", size.to_lowercase()),
            Self::Details => "panel-detail-scroll".into(),
            Self::Frame(s) => format!("{}-frame", s.id()),
            Self::Heading(s) => format!("{}-title", s.id()),
            Self::Caption(s) => format!("{}-description", s.id()),
            Self::Track(s) => s.id().into(),
            Self::Slide(s, i) => format!("{}-slide-{i}", s.id()),
            Self::Numeral(s, i) => format!("{}-slide-{i}-label", s.id()),
            Self::Arrow(s, n) => format!("{}-{}", s.id(), if n { "next" } else { "previous" }),
            Self::Page(s, i) => format!("{}-page-{i}", s.id()),
            Self::ProjectTip => "carousel-custom-controls-next-tooltip".into(),
            Self::First => "controlled-first".into(),
            Self::Last => "controlled-last".into(),
            Self::Report => "carousel-controlled-report".into(),
        }
    }
}
impl Desktop {
    pub(in crate::carousel) async fn open(server: bool) -> Self {
        let (view, core) = crate::catalog(server).await;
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
    fn measure(&self, item: Item) -> Bounds<Pixels> {
        self.0
            .named_bounds(&item.name())
            .unwrap_or_else(|| panic!("Measure {item:?}"))
    }
    fn drag_points(&self, section: Section, fraction: f32) -> [gpui::Point<Pixels>; 2] {
        let frame = self.measure(Item::Track(section));
        let from = point(
            frame.left() + frame.size.width * if fraction > 0. { 0.85 } else { 0.15 },
            frame.center().y,
        );
        [from, point(from.x - frame.size.width * fraction, from.y)]
    }
}
impl Gallery for Desktop {
    fn bounds(&self, item: Item) -> Option<Rect> {
        self.0.named_bounds(&item.name()).map(|r| Rect {
            x: r.left().into(),
            y: r.top().into(),
            width: r.size.width.into(),
            height: r.size.height.into(),
        })
    }
    fn text(&mut self, item: Item) -> String {
        self.0
            .named_text(&item.name())
            .unwrap_or_else(|| panic!("Read {item:?}"))
    }
    fn reveal(&mut self, item: Item, area: Item) {
        let viewport = self.measure(area);
        let target = self.measure(item);
        if target.top() < viewport.top() || target.bottom() > viewport.bottom() {
            self.0.scroll_event(ScrollEvent {
                position: point(viewport.left() + px(8.), viewport.center().y),
                delta: ScrollDelta::Pixels(point(px(0.), viewport.center().y - target.center().y)),
                touch_phase: TouchPhase::Moved,
                source: ScrollSource::Pointer,
                ..Default::default()
            });
            self.0.redraw();
        }
    }
    fn tap(&mut self, item: Item) {
        let center = self.measure(item).center();
        self.0.pointer_press(center);
        self.0.pointer_release(center);
        self.0.redraw();
    }
    fn focus(&mut self, item: Item) -> bool {
        self.0.focus_named(&item.name())
    }
    fn focused(&mut self, item: Item) -> bool {
        self.0.focused_name().as_ref() == Some(&item.name())
    }
    fn key(&mut self, key: &str) {
        self.0.press_key(key);
        self.0.redraw();
    }
    fn enter(&mut self, item: Item) -> bool {
        let accepted = self.0.enter_named(&item.name());
        self.0.redraw();
        accepted
    }
    fn hover(&mut self, item: Item) {
        self.0.pointer_hover(self.measure(item).center());
        self.0.advance_animation(Duration::from_secs(1));
        self.0.redraw();
    }
    fn selected(&self, item: Item) -> Option<bool> {
        self.0.selected_flag(&item.name())
    }
    fn mark(&self, item: Item) -> Option<String> {
        self.0.named_menu_mark(&item.name())
    }
    fn icon(&self, section: Section, next: bool) -> Option<Icon> {
        let icon = format!("{}-icon", Item::Arrow(section, next).name());
        self.0
            .image_source(&icon)
            .map(|source| match source.as_str() {
                "/explorer-media/chevron-left.svg" => Icon::Left,
                "/explorer-media/chevron-right.svg" => Icon::Right,
                "/explorer-media/chevron-up.svg" => Icon::Up,
                "/explorer-media/chevron-down.svg" => Icon::Down,
                _ => Icon::Other,
            })
    }
    fn accessible_buttons(&mut self) -> Vec<String> {
        let tree: serde_json::Value =
            serde_json::from_str(&self.0.current_accessibility_tree().expect("Read controls"))
                .expect("Decode controls");
        tree["nodes"]
            .as_object()
            .expect("Read nodes")
            .values()
            .filter(|n| n["aria"]["role"] == "Button")
            .filter_map(|n| n["aria"]["label"].as_str().map(str::to_owned))
            .collect()
    }
    fn start_drag(&mut self, section: Section, fraction: f32) {
        let [from, to] = self.drag_points(section, fraction);
        self.0.pointer_press(from);
        self.0.pointer_drag(to);
        self.0.redraw();
    }
    fn release_drag(&mut self, section: Section, fraction: f32) {
        let [_, to] = self.drag_points(section, fraction);
        self.0.advance_animation(Duration::from_millis(300));
        self.0.pointer_release(to);
        self.0.redraw();
    }
    fn drag_diagonally(&mut self, section: Section) {
        let from = self.measure(Item::Track(section)).center();
        let to = point(from.x - px(250.), from.y + px(12.));
        self.0.pointer_press(from);
        self.0.pointer_drag(point(from.x - px(3.), to.y));
        self.0.pointer_drag(to);
        self.0.pointer_release(to);
        self.0.redraw();
    }
    fn wheel_pair(&mut self, section: Section) {
        let position = self.measure(Item::Track(section)).center();
        for _ in 0..2 {
            self.0.scroll_event(ScrollEvent {
                position,
                delta: ScrollDelta::Lines(point(-1., 0.)),
                touch_phase: TouchPhase::Moved,
                ..Default::default()
            });
            self.0.advance_animation(Duration::from_millis(10));
        }
        self.0.advance_animation(Duration::from_millis(100));
        self.0.redraw();
    }
    fn swipe(&mut self, section: Section, cancel: bool) -> Vec<f32> {
        let position = self.measure(Item::Track(section)).center();
        let (end, delta) = if cancel {
            (TouchPhase::Cancelled, point(px(-245.), px(0.)))
        } else {
            (TouchPhase::Ended, point(px(0.), px(-120.)))
        };
        let mut positions = Vec::new();
        for (phase, movement) in [
            (TouchPhase::Started, point(px(0.), px(0.))),
            (TouchPhase::Moved, delta),
            (TouchPhase::Moved, delta * 0.2),
            (end, point(px(0.), px(0.))),
        ] {
            self.0.scroll_event(ScrollEvent {
                position,
                delta: ScrollDelta::Pixels(movement),
                touch_phase: phase,
                ..Default::default()
            });
            self.0.redraw();
            if phase == TouchPhase::Moved {
                let position = if cancel {
                    self.measure(Item::Slide(section, 1)).center().x
                } else {
                    self.measure(Item::Track(section)).top()
                };
                positions.push(position.into());
            }
        }
        positions
    }
}
