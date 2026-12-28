//! Drive visible input and record independent host measurements.
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, ScrollDelta, ScrollEvent, TouchPhase};

pub(super) struct Driver(HeadlessDesktop);

#[derive(Debug)]
pub(super) struct Choice {
    pub focused: bool,
    pub ink: Option<String>,
    pub surface: Option<u32>,
    pub border: Option<u32>,
}

#[derive(Clone, Copy)]
pub(super) enum Window {
    SmallestWide,
    Short,
    Narrow,
    Collapse,
}

#[derive(Debug, PartialEq)]
pub(super) struct Header {
    pub title: (f32, f32),
    pub description: (f32, f32),
    pub inset: f32,
}
#[derive(Debug)]
pub(super) struct View {
    pub rail: Option<(f32, f32)>,
    pub pane: (f32, f32),
    pub viewport: (f32, f32),
    pub rule: Option<(f32, f32, bool, Option<u32>)>,
    pub gutters: (f32, f32),
    pub header: Header,
    pub frame: (f32, f32, f32, f32),
    pub badges_top: f32,
    pub dark: bool,
    pub search: bool,
    pub selection: Option<bool>,
    pub query: Option<String>,
    pub title: Option<String>,
    pub back_focused: bool,
}
#[derive(Debug)]
pub(super) struct Catalog {
    pub query: Option<String>,
    pub card_focused: bool,
}
impl Driver {
    fn query(app: &mut HeadlessDesktop, field: &str, text: &str) {
        if app.focus_named(field) {
            for key in text.chars() {
                app.press_key(&key.to_string());
            }
            app.press_key("enter");
        }
    }
    pub(super) async fn start(server: bool, filtered: bool) -> Self {
        let mut catalog = crate::simulated_owned_outcomes::FrameCatalog::setup(server).await;
        catalog.tap("gallery-category").await;
        catalog.tap("category-settings").await;
        let (view, core) = catalog.into_view();
        let mut app = HeadlessDesktop::open_with_launch(
            view,
            Some(core),
            size(px(1141.), px(1399.)),
            crate::native_theme().expect("Explorer styles"),
            &crate::launch_assets(),
            !server,
        );
        app.set_reduce_motion(true);
        app.redraw();
        if filtered {
            Self::query(&mut app, "component-search", "combobox");
        }
        app.redraw();
        let list = app
            .named_bounds("component-results-scroll")
            .expect("Catalog");
        let card = app.named_bounds("Combobox").expect("Filtered card");
        if !list.contains(&card.center()) {
            app.scroll_to_offset(
                "component-results-scroll",
                list.center().y - card.center().y,
            );
            app.redraw();
        }
        let card = app
            .named_bounds("Combobox")
            .expect("Combobox after scrolling");
        if list.contains(&card.center()) {
            app.pointer_press(card.center());
            app.pointer_release(card.center());
            app.redraw();
        }
        Self(app)
    }
    pub(super) fn observe(&mut self) -> View {
        let app = &mut self.0;
        let rail = app.named_bounds("panel-side");
        let main = app.named_bounds("panel-detail-main").expect("Main pane");
        let viewport = app
            .named_bounds("panel-detail-scroll")
            .expect("Detail viewport");
        let frame = app
            .named_bounds("combobox-default-frame")
            .expect("Default frame");
        let title = app.named_bounds("panel-title").expect("Title");
        let description = app.named_bounds("panel-description").expect("Subtitle");
        let badges = app
            .named_bounds("combobox-badges-frame")
            .expect("Badges frame");
        let rule = app.named_bounds("panel-side-divider").map(|line| {
            let painted = line.scale(app.scale_factor());
            let color = app
                .painted_quads()
                .iter()
                .filter(|quad| {
                    quad.bounds == painted && quad.content_mask.bounds.contains(&painted.center())
                })
                .filter_map(|quad| quad.background.as_solid())
                .find(|color| color.a > 0.)
                .map(|color| u32::from(color.to_rgb()));
            (
                line.left().into(),
                line.size.width.into(),
                line.top() == main.top() && line.bottom() == main.bottom(),
                color,
            )
        });
        View {
            rail: rail.map(|r| (r.left().into(), r.right().into())),
            pane: (main.left().into(), main.size.width.into()),
            viewport: (viewport.left().into(), viewport.size.width.into()),
            rule,
            gutters: (
                (frame.left() - viewport.left()).into(),
                (viewport.right() - frame.right()).into(),
            ),
            header: Header {
                title: (title.left().into(), title.top().into()),
                description: (description.left().into(), description.top().into()),
                inset: (title.left() - main.left()).into(),
            },
            frame: (
                frame.left().into(),
                frame.top().into(),
                frame.size.width.into(),
                frame.size.height.into(),
            ),
            badges_top: badges.top().into(),
            dark: app.is_dark(),
            search: app.named_bounds("panel-side-search").is_some(),
            selection: app.selected_flag("panel-side-Combobox"),
            query: app.named_value("panel-side-search"),
            title: app.named_text("panel-title"),
            back_focused: app.focused_name().as_deref() == Some("panel-back"),
        }
    }
    pub(super) fn switch_theme(&mut self) -> bool {
        let accepted = self.0.enter_named("catalog-theme");
        self.0.redraw();
        accepted
    }
    pub(super) fn filter(&mut self) {
        Self::query(&mut self.0, "panel-side-search", "combo");
        self.0.redraw();
    }
    pub(super) fn scroll(&mut self) {
        let pane = self
            .0
            .named_bounds("panel-detail-scroll")
            .expect("Visible detail");
        self.0.scroll_event(ScrollEvent {
            position: pane.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-1233.))),
            touch_phase: TouchPhase::Moved,
            ..Default::default()
        });
        self.0.redraw();
    }
    pub(super) fn focus_search(&mut self) -> bool {
        self.0.focus_named("panel-side-search")
    }
    pub(super) fn next_choice(&mut self) -> Choice {
        let app = &mut self.0;
        app.press_key("tab");
        app.redraw();
        let rail = app
            .named_bounds("panel-side")
            .expect("Navigation rail")
            .scale(app.scale_factor());
        let choice = app
            .named_bounds("panel-side-Combobox")
            .expect("Filtered choice")
            .scale(app.scale_factor());
        let quads = app.painted_quads();
        Choice {
            focused: app.focused_name().as_deref() == Some("panel-side-Combobox"),
            ink: app.named_text_color("panel-side-Combobox"),
            surface: quads
                .iter()
                .filter(|q| q.bounds == rail)
                .filter_map(|q| q.background.as_solid())
                .find(|c| c.a > 0.)
                .map(|c| u32::from(c.to_rgb())),
            border: quads
                .iter()
                .find(|q| {
                    q.bounds == choice
                        && q.border_color.a > 0.
                        && q.border_widths.left > px(0.).scale(app.scale_factor())
                })
                .map(|q| u32::from(q.border_color.to_rgb())),
        }
    }
    pub(super) fn focus_choice(&mut self) -> bool {
        self.0.focus_named("panel-side-Combobox")
    }
    pub(super) fn resize(&mut self, window: Window) {
        let (width, height) = match window {
            Window::SmallestWide => (841., 900.),
            Window::Short => (640., 590.),
            Window::Narrow => (390., 844.),
            Window::Collapse => (840., 900.),
        };
        self.0.resize(size(px(width), px(height)));
        self.0.redraw();
    }
    pub(super) fn enter(&mut self) -> Catalog {
        self.0.press_key("enter");
        self.0.redraw();
        Catalog {
            query: self.0.named_value("component-search"),
            card_focused: self.0.focused_name().as_deref() == Some("Combobox"),
        }
    }
}
