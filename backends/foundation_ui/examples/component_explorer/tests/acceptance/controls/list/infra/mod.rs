//! Drive the `List` gallery through `HeadlessDesktop` in local and signed server modes.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_ui::stories::explorer::ListSeed;
use foundation_ui::components::collections::ListCompany;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

use super::protocol::{Input, ListFixture, ListPanel, Rect};

const WIDTH: f32 = 1141.0;
const HEIGHT: f32 = 1399.0;

pub(super) struct SimulatedList<const SERVER: bool>(DesktopList);

pub(super) struct DesktopList {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedList<SERVER> {
    pub(super) async fn setup(fixture: ListFixture) -> Self {
        let ctx = foundation_core::env::host();
        if let Some(seed) = build_seed(fixture) {
            ctx.store(seed);
        }
        let (view, core) = crate::catalog_with_context(SERVER, ctx).await;
        let height = if fixture == ListFixture::JumpSet {
            1600.0
        } else {
            HEIGHT
        };
        let mut app = HeadlessDesktop::open_with_launch_and_platform_text(
            view,
            Some(core),
            size(px(WIDTH), px(height)),
            crate::native_theme().expect("Load desktop styles"),
            &crate::launch_assets(),
            !SERVER,
        );
        app.set_reduce_motion(true);
        app.redraw();
        Self(DesktopList { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopList {
        &mut self.0
    }
}

fn build_seed(fixture: ListFixture) -> Option<ListSeed> {
    match fixture {
        ListFixture::KitDefault => None,
        ListFixture::FiveCompany => Some(ListSeed {
            records: five_company_records(),
            suppressed_sections: vec![0, 2, 3],
            lazy_batches: Vec::new(),
            refresh_updates: Some(vec![
                ("c1".to_owned(), 960.00, -5.50),
                ("c4".to_owned(), 70.00, 35.00),
            ]),
        }),
        ListFixture::JumpSet => {
            let mut records = five_company_records();
            for n in 1..=24 {
                records.push(ListCompany::from_percent(
                    format!("office-{n}"),
                    4,
                    "Commercial Real Estate",
                    format!("Office {n}"),
                    40.00,
                    0.00,
                ));
            }
            records.push(ListCompany::from_percent(
                "harbor",
                5,
                "Program Development",
                "Harbor Labs",
                40.00,
                0.00,
            ));
            for n in 1..=24 {
                records.push(ListCompany::from_percent(
                    format!("gallery-{n}"),
                    6,
                    "Fine Art",
                    format!("Gallery {n}"),
                    40.00,
                    0.00,
                ));
            }
            Some(ListSeed {
                records,
                suppressed_sections: vec![0, 2, 3],
                lazy_batches: Vec::new(),
                refresh_updates: None,
            })
        }
        ListFixture::TwoVeums => {
            let mut records = five_company_records();
            records.push(ListCompany::from_percent(
                "veum-10",
                10,
                "Writing and Editing",
                "Veum Group",
                40.19,
                29.78,
            ));
            Some(ListSeed {
                records,
                suppressed_sections: vec![0, 2, 3],
                lazy_batches: Vec::new(),
                refresh_updates: None,
            })
        }
        ListFixture::ZeroChange => Some(ListSeed {
            records: vec![ListCompany::from_percent(
                "zero",
                1,
                "Staffing and Recruiting",
                "Flatline LLC",
                40.00,
                0.00,
            )],
            suppressed_sections: Vec::new(),
            lazy_batches: Vec::new(),
            refresh_updates: None,
        }),
        ListFixture::LazyThreshold
        | ListFixture::LazyGroupFilter
        | ListFixture::LazyCap => build_lazy_seed(fixture),
    }
}

fn build_lazy_seed(fixture: ListFixture) -> Option<ListSeed> {
    match fixture {
        ListFixture::LazyThreshold => {
            let mut records = vec![ListCompany::from_percent(
                "alpha",
                0,
                "Hidden A",
                "Alpha",
                1.00,
                0.00,
            )];
            for n in 1..=200 {
                records.push(ListCompany::from_percent(
                    format!("studio-{n}"),
                    6,
                    "Fine Art",
                    format!("Studio {n}"),
                    40.00,
                    0.00,
                ));
            }
            let batch: Vec<ListCompany> = (201..=400)
                .map(|n| {
                    ListCompany::from_percent(
                        format!("studio-{n}"),
                        6,
                        "Fine Art",
                        format!("Studio {n}"),
                        40.00,
                        0.00,
                    )
                })
                .collect();
            Some(ListSeed {
                records,
                suppressed_sections: vec![0, 2, 3],
                lazy_batches: vec![batch],
                refresh_updates: None,
            })
        }
        ListFixture::LazyGroupFilter => {
            let records = five_company_records();
            let mut batch: Vec<ListCompany> = (1..=199)
                .map(|n| {
                    ListCompany::from_percent(
                        format!("filler-{n}"),
                        1,
                        "Staffing and Recruiting",
                        format!("Filler Corp {n}"),
                        40.00,
                        0.00,
                    )
                })
                .collect();
            batch.push(ListCompany::from_percent(
                "fine-group",
                6,
                "Fine Art",
                "Atelier Group",
                40.00,
                0.00,
            ));
            Some(ListSeed {
                records,
                suppressed_sections: vec![0, 2, 3],
                lazy_batches: vec![batch],
                refresh_updates: None,
            })
        }
        ListFixture::LazyCap => {
            let mut records = vec![ListCompany::from_percent(
                "alpha",
                0,
                "Hidden A",
                "Alpha",
                1.00,
                0.00,
            )];
            for n in 1..=5899 {
                records.push(ListCompany::from_percent(
                    format!("studio-{n}"),
                    6,
                    "Fine Art",
                    format!("Studio {n}"),
                    40.00,
                    0.00,
                ));
            }
            let batch1: Vec<ListCompany> = (5900..=6099)
                .map(|n| {
                    ListCompany::from_percent(
                        format!("studio-{n}"),
                        6,
                        "Fine Art",
                        format!("Studio {n}"),
                        40.00,
                        0.00,
                    )
                })
                .collect();
            let batch2: Vec<ListCompany> = (6100..=6299)
                .map(|n| {
                    ListCompany::from_percent(
                        format!("studio-{n}"),
                        6,
                        "Fine Art",
                        format!("Studio {n}"),
                        40.00,
                        0.00,
                    )
                })
                .collect();
            Some(ListSeed {
                records,
                suppressed_sections: vec![0, 2, 3],
                lazy_batches: vec![batch1, batch2],
                refresh_updates: None,
            })
        }
        _ => None,
    }
}

fn five_company_records() -> Vec<ListCompany> {
    vec![
        ListCompany::from_percent("c0", 0, "Hidden A", "Alpha", 1.00, 0.00),
        ListCompany::from_percent(
            "c1",
            1,
            "Staffing and Recruiting",
            "Feeney and Hartmann Group",
            951.77,
            -11.12,
        ),
        ListCompany::from_percent("c2", 2, "Hidden B", "Bravo", 2.00, 0.00),
        ListCompany::from_percent("c3", 3, "Hidden C", "Charlie", 3.00, 0.00),
        ListCompany::from_percent(
            "c4",
            4,
            "Commercial Real Estate",
            "Brekke and Witting Group",
            743.29,
            -16.81,
        ),
        ListCompany::from_percent(
            "c5",
            5,
            "Program Development",
            "Rippin and Yost and Sons",
            240.26,
            30.28,
        ),
        ListCompany::from_percent("c6", 1, "Staffing and Recruiting", "Veum Group", 66.80, 31.78),
        ListCompany::from_percent("c7", 6, "Fine Art", "Littel and Harris Group", 451.83, -49.87),
    ]
}

fn settle(app: &mut HeadlessDesktop) {
    for _ in 0..4 {
        app.redraw();
    }
}

fn replace_search(app: &mut HeadlessDesktop, text: &str) -> bool {
    if !app.focus_named("list-search") {
        return false;
    }
    let existing = app
        .draft_value("list-search")
        .map_or(0, |value| value.chars().count());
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
    settle(app);
    true
}

impl ListPanel for DesktopList {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenList => {
                let opened = self.app.enter_named("List");
                settle(&mut self.app);
                opened
            }
            Input::Click(name) => {
                if let (Some(detail), Some(target)) = (
                    self.app.named_bounds("panel-detail-scroll"),
                    self.app.named_bounds(name),
                ) {
                    if target.top() < detail.top() {
                        self.app.scroll_event(ScrollEvent {
                            position: detail.center(),
                            delta: ScrollDelta::Pixels(point(
                                px(0.0),
                                detail.top() + px(8.0) - target.top(),
                            )),
                            modifiers: Modifiers::default(),
                            touch_phase: TouchPhase::Moved,
                            source: ScrollSource::Pointer,
                        });
                        settle(&mut self.app);
                    }
                }
                if let Some(bounds) = self.app.named_bounds(name) {
                    let center = bounds.center();
                    self.app.pointer_press(center);
                    self.app.pointer_release(center);
                    settle(&mut self.app);
                    true
                } else {
                    false
                }
            }
            Input::TypeSearch(text) => replace_search(&mut self.app, text),
            Input::Key(key) => {
                let focused = self.app.focus_named("list-rows")
                    || self.app.focus_named("list-row-c6")
                    || self.app.focus_named("list-row-c1")
                    || self.app.focus_named("list-loading-row-0")
                    || self.app.focus_named("list-gallery");
                if focused {
                    self.app.press_key(key);
                    settle(&mut self.app);
                }
                true
            }
            Input::RightClick(name) => {
                if let Some(bounds) = self.app.named_bounds(name) {
                    self.app.pointer_secondary_click(bounds.center());
                    settle(&mut self.app);
                    true
                } else {
                    false
                }
            }
            Input::ClickOutside => {
                if !self.app.invoke_named("list-outside-clear") {
                    if let Some(heading) = self.app.named_bounds("panel-title") {
                        self.app.pointer_press(heading.center());
                        self.app.pointer_release(heading.center());
                    }
                }
                settle(&mut self.app);
                true
            }
            Input::AdvanceOneSecond => {
                self.app.advance_animation(Duration::from_millis(1050));
                settle(&mut self.app);
                true
            }
            other => act_scroll_or_drag(&mut self.app, other),
        };
        settle(&mut self.app);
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

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.app.named_bounds(name).is_some())
    }

    fn enabled(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(self.app.named_enabled(name))
    }

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        ready(self.app.named_bounds(name).map(|b| Rect {
            left: f32::from(b.left()),
            top: f32::from(b.top()),
            width: f32::from(b.size.width),
            height: f32::from(b.size.height),
        }))
    }

    fn selected_flag(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(self.app.selected_flag(name))
    }

    fn checked_flag(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(
            self.app
                .named_bounds(name)
                .map(|_| self.app.named_bounds(&format!("{name}-check")).is_some()),
        )
    }

    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.image_source(name))
    }

    fn text_color(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.named_text_color(name))
    }

    fn has_blue_insertion_line(&mut self, row_id: &str) -> impl Future<Output = bool> {
        let Some(bounds) = self.app.named_bounds(row_id) else {
            return ready(false);
        };
        let scale = self.app.scale_factor();
        let expected = bounds.scale(scale);
        let found = self.app.painted_quads().iter().any(|quad| {
            if !expected.intersects(&quad.bounds) {
                return false;
            }
            let h = quad.bounds.size.height.0 / scale;
            if (h - 2.0).abs() > 0.5 {
                return false;
            }
            quad.background.as_solid().is_some_and(|color| {
                let rgba: gpui::Rgba = color.into();
                (rgba.r - f32::from(0x24u8) / 255.0).abs() <= 0.02
                    && (rgba.g - f32::from(0x57u8) / 255.0).abs() <= 0.02
                    && (rgba.b - f32::from(0xC5u8) / 255.0).abs() <= 0.02
            })
        });
        ready(found)
    }
}

fn act_scroll_or_drag(app: &mut HeadlessDesktop, input: Input) -> bool {
    match input {
        Input::ScrollToBottom(viewport) => {
            if app.named_bounds(viewport).is_some() {
                app.scroll_to_offset(viewport, px(-100_000_000.0));
                settle(app);
                true
            } else {
                app.named_bounds("list-empty-icon").is_some()
            }
        }
        Input::ScrollBy(viewport, delta_y) => {
            if let Some(bounds) = app.named_bounds(viewport) {
                app.scroll_event(ScrollEvent {
                    position: bounds.center(),
                    delta: ScrollDelta::Pixels(point(px(0.0), px(delta_y))),
                    modifiers: Modifiers::default(),
                    touch_phase: TouchPhase::Moved,
                    source: ScrollSource::Pointer,
                });
                settle(app);
                true
            } else {
                false
            }
        }
        Input::DragAboveCenter(source, target) => {
            if let (Some(src), Some(dst)) = (app.named_bounds(source), app.named_bounds(target)) {
                let start = src.center();
                let end = point(dst.center().x, dst.top() + px(4.0));
                app.pointer_press(start);
                app.pointer_drag(point(start.x, start.y - px(6.0)));
                app.pointer_drag(end);
                app.pointer_release(end);
                settle(app);
                true
            } else {
                false
            }
        }
        Input::DragBelowCenter(source, target) => {
            if let (Some(src), Some(dst)) = (app.named_bounds(source), app.named_bounds(target)) {
                let start = src.center();
                let end = point(dst.center().x, dst.bottom() - px(4.0));
                app.pointer_press(start);
                app.pointer_drag(point(start.x, start.y + px(6.0)));
                app.pointer_drag(end);
                app.pointer_release(end);
                settle(app);
                true
            } else {
                false
            }
        }
        Input::DragOutside(source) => {
            if let Some(src) = app.named_bounds(source) {
                let start = src.center();
                let outside = point(px(30.0), px(30.0));
                app.pointer_press(start);
                app.pointer_drag(point(start.x, start.y - px(6.0)));
                app.pointer_drag(outside);
                app.pointer_release(outside);
                settle(app);
                true
            } else {
                false
            }
        }
        Input::HoverDragAbove(source, target) => {
            if let (Some(src), Some(dst)) = (app.named_bounds(source), app.named_bounds(target)) {
                let start = src.center();
                let end = point(dst.center().x, dst.top() + px(4.0));
                app.pointer_press(start);
                app.pointer_drag(point(start.x, start.y - px(6.0)));
                app.pointer_drag(end);
                app.redraw();
                true
            } else {
                false
            }
        }
        Input::HoverDragBelow(_source, target) => {
            if let Some(dst) = app.named_bounds(target) {
                let end = point(dst.center().x, dst.bottom() - px(4.0));
                app.pointer_drag(end);
                app.redraw();
                true
            } else {
                false
            }
        }
        Input::CancelActiveDrag => {
            app.pointer_release(point(px(30.0), px(30.0)));
            settle(app);
            true
        }
        _ => false,
    }
}
