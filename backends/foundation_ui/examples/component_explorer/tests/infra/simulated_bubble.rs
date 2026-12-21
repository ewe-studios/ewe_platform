//! Map user actions and visible Bubble content to the simulated desktop.
use crate::bubble::protocol::{
    BubblePage,
    Part::{self, *},
    Region,
};
use foundation_ui_native::desktop::{px, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};
use std::future::{ready, Future};

pub(crate) async fn open(server: bool) -> HeadlessDesktop {
    let mut host = preview(server).await;
    assert!(host.enter_named("Bubble"));
    host.redraw();
    assert_eq!(host.surface_error(), None);
    host
}

pub(crate) async fn preview(server: bool) -> HeadlessDesktop {
    let mut catalog = crate::simulated_owned_outcomes::FrameCatalog::setup(server).await;
    catalog.tap("gallery-category").await;
    catalog.tap("category-messages").await;
    let (view, core) = catalog.into_view();
    let mut host = HeadlessDesktop::open_with_launch(
        view,
        Some(core),
        gpui::size(px(1141.), px(1399.)),
        crate::native_theme().expect("Load Explorer theme"),
        &crate::launch_assets(),
        !server,
    );
    if host.is_dark() {
        assert!(host.enter_named("catalog-theme"));
        host.redraw();
    }
    assert!(!host.is_dark());
    host
}

fn name(part: Part) -> String {
    match part {
        Back => "panel-back",
        Title => "panel-title",
        Viewport => "panel-detail-scroll",
        Description => "panel-description",
        Heading(i) => return format!("bubble-heading-{i}"),
        Caption(i) => return format!("bubble-caption-{i}"),
        Variant(i) => return format!("bubble-variant-{i}"),
        Group(i) => return format!("bubble-group-{i}"),
        Incoming => "bubble-incoming",
        Outgoing => "bubble-outgoing",
        Feedback => "bubble-message",
        Like => "bubble-like",
        Edges => "bubble-edges",
        Sparkle => "bubble-sparkle",
        Guide => "bubble-guide",
        Documentation => "bubble-documentation-link",
        Report => "bubble-report",
        OpenReport => "bubble-open-report",
        Review => "bubble-review",
        FocusRings => "bubble-focus-rings",
        MenuAdvice => "bubble-menu-advice",
        Disclosure => "bubble-toggle-details",
        Delivery => "bubble-delivery",
        Read => "bubble-delivery-details",
        Failure => "bubble-failure",
        Info => "bubble-show-error",
        ErrorTitle => "bubble-error-title",
        ErrorReason => "bubble-error-reason",
        Tile => "bubble-tile",
        Preview => "bubble-preview",
        File => "bubble-file",
        Metadata => "bubble-metadata",
        Paragraph => "bubble-paragraph",
        Success => "bubble-success",
    }
    .to_owned()
}
fn reveal(host: &mut HeadlessDesktop, part: Part) {
    let target = name(part);
    let viewport = host
        .named_bounds("panel-detail-scroll")
        .expect("Measure the detail viewport");
    let item = host
        .named_bounds(&target)
        .unwrap_or_else(|| panic!("Find {part:?}"));
    if item.top() < viewport.top() || item.bottom() > viewport.bottom() {
        host.scroll_event(ScrollEvent {
            position: viewport.center(),
            delta: ScrollDelta::Pixels(point(px(0.), viewport.center().y - item.center().y)),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        host.redraw();
    }
    let shown = host
        .named_bounds(&target)
        .expect("Find the scrolled target");
    assert!(
        shown.top() >= viewport.top()
            && shown.bottom() <= viewport.bottom()
            && shown.left() >= viewport.left()
            && shown.right() <= viewport.right(),
        "Reveal {part:?}"
    );
}

use crate::bubble::protocol::{Color, Face};

fn over_white(c: gpui::Rgba) -> Color {
    let channel = |v: f32| 1. - c.a * (1. - v);
    Color(channel(c.r), channel(c.g), channel(c.b))
}

impl BubblePage for HeadlessDesktop {
    fn icon(&self, part: Part) -> impl Future<Output = Option<String>> {
        ready(
            self.image_source(&format!("{}-icon", name(part)))
                .map(|path| path.rsplit('/').next().unwrap().to_owned()),
        )
    }
    fn face(&mut self, part: Part) -> impl Future<Output = Face> {
        reveal(self, part);
        let id = name(part);
        let scale = self.scale_factor();
        let b = self.named_bounds(&id).unwrap().scale(scale);
        let color = self
            .named_text_color(&id)
            .unwrap_or_else(|| panic!("Read text color for {part:?}"));
        let text = over_white(
            gpui::Rgba::try_from(color.as_str()).expect("Decode the visible text color"),
        );
        let mut result = Face {
            fill: None,
            outline: None,
            text,
            radius: [0.; 4],
            widths: [0.; 4],
        };
        for quad in self.painted_quads().into_iter().filter(|q| q.bounds == b) {
            if let Some(c) = quad.background.as_solid().filter(|c| c.a > 0.) {
                result.fill = Some(over_white(c.into()));
            }
            let r = quad.corner_radii;
            if quad.border_color.a > 0. || quad.background.as_solid().is_some_and(|c| c.a > 0.) {
                result.radius =
                    [r.top_left, r.top_right, r.bottom_left, r.bottom_right].map(|v| v.0 / scale);
            }
            let w = quad.border_widths;
            if quad.border_color.a > 0.
                && [w.top, w.bottom, w.left, w.right].iter().any(|v| v.0 > 0.)
            {
                result.widths = [w.top, w.bottom, w.left, w.right].map(|v| v.0 / scale);
                result.outline = Some(over_white(quad.border_color.into()));
            }
        }
        ready(result)
    }

    fn text(&mut self, part: Part) -> impl Future<Output = Option<String>> {
        let key = name(part);
        ready(
            if matches!(
                part,
                Variant(_)
                    | Group(_)
                    | Incoming
                    | Outgoing
                    | Feedback
                    | Edges
                    | Failure
                    | Delivery
                    | Paragraph
                    | Success
            ) {
                self.named_text(&format!("{key}-text"))
                    .or_else(|| self.named_text(&key))
            } else {
                self.named_text(&key)
            },
        )
    }
    fn region(&mut self, part: Part) -> impl Future<Output = Region> {
        let b = self
            .named_bounds(&name(part))
            .unwrap_or_else(|| panic!("Measure {part:?}"));
        assert!(
            b.size.width > px(0.) && b.size.height > px(0.),
            "Empty {part:?}"
        );
        ready(Region {
            left: b.left().into(),
            right: b.right().into(),
            top: b.top().into(),
            bottom: b.bottom().into(),
        })
    }
    fn click(&mut self, part: Part) -> impl Future<Output = ()> {
        reveal(self, part);
        let center = self.named_bounds(&name(part)).unwrap().center();
        self.pointer_press(center);
        self.pointer_release(center);
        self.redraw();
        ready(())
    }
    fn reveal(&mut self, part: Part) -> impl Future<Output = ()> {
        reveal(self, part);
        ready(())
    }
    fn short_window(&mut self) -> impl Future<Output = ()> {
        // Keep the reference width and make the user scroll past the failure.
        self.resize(gpui::size(px(1141.), px(530.)));
        self.redraw();
        ready(())
    }
    fn backgrounds(&mut self) -> impl Future<Output = Vec<(Region, Color)>> {
        let scale = self.scale_factor();
        ready(
            self.painted_quads()
                .into_iter()
                .filter_map(|q| {
                    let fill = q.background.as_solid().filter(|c| c.a > 0.)?;
                    Some((
                        Region {
                            left: q.bounds.left().0 / scale,
                            right: q.bounds.right().0 / scale,
                            top: q.bounds.top().0 / scale,
                            bottom: q.bounds.bottom().0 / scale,
                        },
                        over_white(fill.into()),
                    ))
                })
                .collect(),
        )
    }
    fn has_bounds(&self, part: Part) -> impl Future<Output = bool> {
        ready(self.named_bounds(&name(part)).is_some())
    }
    fn painted_boxes(&mut self) -> impl Future<Output = Vec<Region>> {
        let scale = self.scale_factor();
        ready(
            self.painted_quads()
                .into_iter()
                .filter(|q| {
                    q.background.as_solid().is_some_and(|c| c.a > 0.)
                        || (q.border_color.a > 0. && q.border_widths.top.0 > 0.)
                })
                .map(|q| Region {
                    left: q.bounds.left().0 / scale,
                    right: q.bounds.right().0 / scale,
                    top: q.bounds.top().0 / scale,
                    bottom: q.bounds.bottom().0 / scale,
                })
                .collect(),
        )
    }
    fn focused(&mut self, part: Part) -> impl Future<Output = bool> {
        ready(self.focused_name() == Some(name(part)))
    }
    fn selected(&mut self, part: Part) -> impl Future<Output = bool> {
        let key = name(part);
        ready(self.selected_flag(&key) == Some(true) || self.checked_flag(&key) == Some(true))
    }
    fn press(&mut self, key: &str) -> impl Future<Output = ()> {
        self.press_key(key);
        self.redraw();
        assert_eq!(self.surface_error(), None);
        ready(())
    }
    fn hover(&mut self, part: Part) -> impl Future<Output = ()> {
        reveal(self, part);
        self.pointer_hover(self.named_bounds(&name(part)).unwrap().center());
        self.advance_animation(std::time::Duration::from_secs(1));
        self.redraw();
        ready(())
    }
    fn shows_hint(&mut self, hint: &str) -> impl Future<Output = bool> {
        ready([Like, Read, Info].into_iter().any(|part| {
            self.named_text(&format!("{}-tooltip", name(part)))
                .as_deref()
                == Some(hint)
        }))
    }
    fn destinations(&mut self) -> impl Future<Output = Vec<String>> {
        ready(self.take_link_requests())
    }
}
