//! Drive the `Empty` gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, ScrollDelta, ScrollEvent, TouchPhase};

use super::protocol::{EmptyPanel, Input, Rect};

const WIDTH: f32 = 1141.0;
const HEIGHT: f32 = 1399.0;
const DOCS_URL: &str = "https://gpui-kit.com/docs/getting-started";

pub(super) struct SimulatedEmpty<const SERVER: bool>(DesktopEmpty);

pub(super) struct DesktopEmpty {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedEmpty<SERVER> {
    pub(super) async fn setup() -> Self {
        let (view, core) = crate::catalog(SERVER).await;
        let launch = crate::launch_assets()
            .with_external_link("empty-learn-more", DOCS_URL, DOCS_URL)
            .with_external_link("empty-read-docs", DOCS_URL, DOCS_URL);
        let mut app = HeadlessDesktop::open_with_launch_and_platform_text(
            view,
            Some(core),
            size(px(WIDTH), px(HEIGHT)),
            crate::native_theme().expect("Load desktop styles"),
            &launch,
            !SERVER,
        );
        app.set_reduce_motion(true);
        app.redraw();
        Self(DesktopEmpty { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopEmpty {
        &mut self.0
    }
}

fn replace_draft(app: &mut HeadlessDesktop, id: &str, text: &str) -> bool {
    if !app.focus_named(id) {
        return false;
    }
    let existing = app.draft_value(id).map_or(0, |value| value.chars().count());
    for _ in 0..existing {
        app.press_key("backspace");
    }
    for ch in text.chars() {
        if ch == ' ' {
            app.press_key("space");
        } else {
            app.press_key(&ch.to_string());
        }
    }
    app.press_key("enter");
    true
}

fn scroll_detail_to(app: &mut HeadlessDesktop, name: &str) -> bool {
    let Some(detail) = app.named_bounds("panel-detail-scroll") else {
        return false;
    };
    let Some(target) = app.named_bounds(name) else {
        return false;
    };
    if target.center().y >= detail.top() + px(24.0)
        && target.center().y <= detail.bottom() - px(24.0)
    {
        return true;
    }
    app.scroll_event(ScrollEvent {
        position: detail.center(),
        delta: ScrollDelta::Pixels(point(px(0.), detail.center().y - target.center().y)),
        touch_phase: TouchPhase::Moved,
        ..Default::default()
    });
    app.redraw();
    app.named_bounds(name).is_some()
}

impl EmptyPanel for DesktopEmpty {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenEmpty => self.app.enter_named("Empty"),
            Input::Click(name) => {
                scroll_detail_to(&mut self.app, name);
                if let Some(bounds) = self.app.named_bounds(name) {
                    let center = bounds.center();
                    self.app.pointer_press(center);
                    self.app.pointer_release(center);
                    true
                } else {
                    false
                }
            }
            Input::TypeInto(name, text) => {
                scroll_detail_to(&mut self.app, name);
                replace_draft(&mut self.app, name, text)
            }
            Input::ScrollTo(name) => scroll_detail_to(&mut self.app, name),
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

    fn draft(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.draft_value(name))
    }

    fn placeholder(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.named_input_placeholder(name))
    }

    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.image_source(name))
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

    fn focused_name(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.app.focused_name())
    }

    fn has_dashed_border(&mut self, name: &str) -> impl Future<Output = bool> {
        let Some(bounds) = self.app.named_bounds(name) else {
            return ready(false);
        };
        let scale = self.app.scale_factor();
        let expected = bounds.scale(scale);
        let quads = self.app.painted_quads();
        let matched = quads
            .iter()
            .filter(|quad| quad.bounds.intersects(&expected))
            .filter(|quad| {
                let rgba: gpui::Rgba = quad.border_color.into();
                rgba.a > 0.0 && quad.border_widths.top.0 > 0.0
            })
            .count();
        ready(matched >= 1)
    }

    fn has_muted_fill(&mut self, name: &str) -> impl Future<Output = bool> {
        let Some(bounds) = self.app.named_bounds(name) else {
            return ready(false);
        };
        let scale = self.app.scale_factor();
        let expected = bounds.scale(scale);
        let quads = self.app.painted_quads();
        let found = quads.iter().any(|quad| {
            quad.bounds == expected
                && quad
                    .background
                    .as_solid()
                    .is_some_and(|color| color.a > 0.0 && color.l < 0.99)
        });
        ready(found)
    }

    fn take_links(&mut self) -> impl Future<Output = Vec<String>> {
        ready(self.app.take_link_requests())
    }
}
