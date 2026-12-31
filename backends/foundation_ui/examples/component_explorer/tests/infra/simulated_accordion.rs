//! Inspect named Accordion elements through the simulated desktop.

use std::future::{ready, Future};

use super::protocol::{Panel, Rect};
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

pub(super) struct Accordion(HeadlessDesktop);

impl Accordion {
    pub(super) async fn open(server: bool) -> Self {
        // Use the registered actions before the first paint. Each test opens a fresh document.
        let mut catalog = crate::simulated_owned_outcomes::FrameCatalog::setup(server).await;
        catalog.tap("catalog-components").await;
        catalog.tap("Accordion").await;
        let (view, core) = catalog.into_view();
        let mut host = HeadlessDesktop::open_with_launch(
            view,
            Some(core),
            size(px(1141.), px(1399.)),
            crate::native_theme().expect("Read the Explorer theme"),
            &crate::launch_assets(),
            !server,
        );
        host.set_reduce_motion(true);
        Self(host)
    }
}

fn channels(color: gpui::Hsla) -> [u8; 4] {
    use num_traits::ToPrimitive;
    let c: gpui::Rgba = color.into();
    [c.r, c.g, c.b, c.a].map(|v| {
        (v * 255.)
            .round()
            .to_u8()
            .expect("Read a valid color channel")
    })
}

impl Panel for Accordion {
    fn click(&mut self, name: &str) -> impl Future<Output = ()> {
        let point = self
            .0
            .named_bounds(name)
            .unwrap_or_else(|| panic!("Find {name}"))
            .center();
        assert!(
            point.x > px(0.) && point.y > px(0.) && point.x < px(1141.) && point.y < px(1399.),
            "Reach {name}"
        );
        self.0.pointer_press(point);
        self.0.pointer_release(point);
        ready(())
    }
    fn enable_motion(&mut self) -> impl Future<Output = ()> {
        self.0.set_reduce_motion(false);
        ready(())
    }
    fn angle(&self, name: &str) -> impl Future<Output = Option<f32>> {
        ready(self.0.disclosure_angle(name))
    }
    fn advance(&mut self, duration: std::time::Duration) -> impl Future<Output = ()> {
        self.0.advance_animation(duration);
        ready(())
    }
    fn focus(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.0.focus_named(name))
    }
    fn key(&mut self, key: &str) -> impl Future<Output = ()> {
        self.0.press_key(key);
        ready(())
    }
    fn focused(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.0.focused_name())
    }
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.0.named_text(name))
    }
    fn image(&self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.0.image_source(name))
    }
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        ready(self.0.named_bounds(name).map(|b| Rect {
            x: f32::from(b.left()),
            y: f32::from(b.top()),
            width: f32::from(b.size.width),
            height: f32::from(b.size.height),
        }))
    }
    fn expanded(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(self.0.named_expanded(name))
    }
    fn selected(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(self.0.selected_flag(name))
    }
    fn checked(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(self.0.checked_flag(name))
    }
    fn outlined(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(
            self.0.named_bounds(name).is_some() && {
                let scale = self.0.scale_factor();
                let bounds = self
                    .0
                    .named_bounds(name)
                    .expect("Find the frame")
                    .scale(scale);
                let edge = gpui::ScaledPixels(scale);
                self.0.painted_quads().iter().any(|quad| {
                    let b = &quad.border_widths;
                    quad.bounds == bounds
                        && quad.border_color.a > 0.
                        && [b.left, b.top, b.right, b.bottom] == [edge; 4]
                })
            },
        )
    }
    fn fills(&mut self, name: &str) -> impl Future<Output = Vec<[u8; 4]>> {
        let scale = self.0.scale_factor();
        let bounds = self.0.named_bounds(name).expect(name).scale(scale);
        // The renderer splits a rounded rectangle into an interior and four masked edge strips.
        let fragments: Vec<_> = self
            .0
            .painted_quads()
            .into_iter()
            .filter(|q| q.bounds == bounds && !q.background.is_transparent())
            .collect();
        let Some(first) = fragments.first() else {
            return ready(Vec::new());
        };
        let fill = channels(first.background.as_solid().expect("Expect a solid fill"));
        let area = |b: gpui::Bounds<gpui::ScaledPixels>| b.size.width.0 * b.size.height.0;
        let mut covered = 0.;
        for (index, fragment) in fragments.iter().enumerate() {
            let mask = bounds.intersect(&fragment.content_mask.bounds);
            assert!(!mask.is_empty(), "Empty fill on {name}");
            assert_eq!(
                channels(fragment.background.as_solid().expect("Expect a solid fill")),
                fill,
                "Inconsistent fill on {name}"
            );
            for previous in &fragments[..index] {
                assert!(
                    mask.intersect(&previous.content_mask.bounds).is_empty(),
                    "Overlapping fills on {name}"
                );
            }
            covered += area(mask);
        }
        // The sum of fractional strip areas can differ by one floating point unit.
        assert!(
            (covered - area(bounds)).abs() <= area(bounds) * f32::EPSILON,
            "Incomplete fill on {name}. Covered {covered}, expected {}",
            area(bounds)
        );
        ready(vec![fill])
    }
    fn outline_color(&mut self, name: &str) -> impl Future<Output = Option<[u8; 4]>> {
        let scale = self.0.scale_factor();
        let bounds = self
            .0
            .named_bounds(name)
            .expect("Find the frame")
            .scale(scale);
        let edge = gpui::ScaledPixels(scale);
        ready(
            self.0
                .painted_quads()
                .iter()
                .find(|quad| {
                    let b = &quad.border_widths;
                    quad.bounds == bounds
                        && quad.border_color.a > 0.
                        && [b.left, b.top, b.right, b.bottom] == [edge; 4]
                })
                .map(|quad| channels(quad.border_color)),
        )
    }
}
