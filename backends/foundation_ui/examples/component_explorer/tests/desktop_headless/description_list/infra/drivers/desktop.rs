//! Drive the public gallery and measure the visible summary in logical pixels.
use crate::description_list::protocol::{
    Choice, Navigation, Panel, Reading, Setting, Size, SizeChange, Summary,
};
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

#[derive(Debug, Clone, Copy)]
struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Rect {
    pub fn right(self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(self) -> f32 {
        self.y + self.h
    }
}

#[derive(Debug)]
struct Layer {
    pub bounds: Rect,
    pub paint: Rect,
    pub fill: Option<[f32; 4]>,
}

mod geometry;

pub(in crate::description_list) struct Desktop(HeadlessDesktop);
impl Desktop {
    pub(in crate::description_list) async fn setup(server: bool) -> Result<Self, String> {
        let (view, core) = crate::catalog(server).await;
        let mut host = HeadlessDesktop::open_with_launch_and_platform_text(
            view,
            Some(core),
            size(px(1141.), px(1399.)),
            crate::native_theme().map_err(|e| format!("Read Explorer styles: {e:?}"))?,
            &crate::launch_assets(),
            !server,
        );
        host.redraw();
        host.set_reduce_motion(true);
        Ok(Self(host))
    }
    fn settle(&mut self) -> Result<(), String> {
        self.0.redraw();
        self.0.surface_error().map_or(Ok(()), Err)
    }
    fn click(&mut self, name: &str) -> Result<(), String> {
        let point = self
            .0
            .named_bounds(name)
            .ok_or_else(|| format!("Cannot locate {name}"))?
            .center();
        self.0.pointer_press(point);
        self.0.pointer_release(point);
        self.settle()
    }
    fn type_query(&mut self, name: &str, query: &str) -> Result<(), String> {
        if !self.0.focus_named(name) {
            return Err(format!("Cannot focus {name}"));
        }
        for key in query.chars() {
            self.0.press_key(&key.to_string());
        }
        self.0.press_key("enter");
        self.settle()
    }
    fn bounds(&self, name: &str) -> Option<Rect> {
        let b = self.0.named_bounds(name)?;
        Some(Rect {
            x: b.left().into(),
            y: b.top().into(),
            w: b.size.width.into(),
            h: b.size.height.into(),
        })
    }
    fn reading(&mut self, name: &str) -> Reading {
        Reading {
            visible: self.bounds(name).is_some_and(Rect::occupied),
            text: self.0.named_text(name),
        }
    }
    fn choices<const N: usize>(&mut self, names: [&str; N]) -> [Choice; N] {
        let mut bottom = 0.;
        names.map(|name| {
            let gap = self.bounds(name).map(|row| {
                let gap = row.y - bottom;
                bottom = row.bottom();
                gap
            });
            Choice {
                gap,
                label: self.reading(name),
                checked: self
                    .0
                    .selected_flag(name)
                    .or_else(|| self.0.checked_flag(name)),
            }
        })
    }
    fn sizes(&mut self) -> [Choice; 4] {
        self.choices([
            "description-list-size-xsmall",
            "description-list-size-small",
            "description-list-size-medium",
            "description-list-size-large",
        ])
    }
    fn border(&mut self) -> Option<[f32; 4]> {
        let scale = self.0.scale_factor();
        let bounds = self.0.named_bounds("description-list-sample")?.scale(scale);
        self.0.painted_quads().iter().find_map(|quad| {
            let b = &quad.border_widths;
            let widths = [b.left.0, b.top.0, b.right.0, b.bottom.0];
            (quad.bounds == bounds && quad.border_color.a > 0. && widths.iter().any(|w| *w > 0.))
                .then(|| widths.map(|w| w / scale))
        })
    }
    fn layers(&mut self) -> Result<Vec<Layer>, String> {
        let scale = self.0.scale_factor();
        let Some(frame) = self.0.named_bounds("description-list-sample") else {
            return Ok(Vec::new());
        };
        let area = frame.scale(scale);
        let mut layers = Vec::new();
        for q in self.0.painted_quads() {
            let b = q.bounds;
            if b == area
                || !area.contains(&b.center())
                || b.size.width > area.size.width
                || b.size.height > area.size.height
            {
                continue;
            }
            let visible = b.intersect(&q.content_mask.bounds);
            let fill = if q.background.is_transparent() {
                None
            } else {
                let c: gpui::Rgba = q
                    .background
                    .as_solid()
                    .ok_or("Cannot read non-solid paint")?
                    .into();
                Some([c.r, c.g, c.b, c.a].map(|channel| channel * 255.))
            };
            layers.push(Layer {
                bounds: Rect {
                    x: b.left().0 / scale,
                    y: b.top().0 / scale,
                    w: b.size.width.0 / scale,
                    h: b.size.height.0 / scale,
                },
                paint: Rect {
                    x: visible.left().0 / scale,
                    y: visible.top().0 / scale,
                    w: visible.size.width.0 / scale,
                    h: visible.size.height.0 / scale,
                },
                fill,
            });
        }
        Ok(layers)
    }
}
impl Panel for Desktop {
    fn scroll_detail(
        &mut self,
        width: f32,
        height: f32,
    ) -> Result<crate::description_list::protocol::ScrollEvidence, String> {
        self.0.resize(size(px(width), px(height)));
        self.settle()?;
        let sample_before = self
            .bounds("description-list-sample")
            .ok_or("Find the summary")?;
        let status_before = self.bounds("panel-status-name").ok_or("Read the status")?;
        let viewport = self.bounds("panel-detail-scroll").ok_or("Read viewport")?;
        self.0.scroll_event(gpui::ScrollEvent {
            position: gpui::point(
                px(viewport.x + viewport.w / 2.),
                px(viewport.y + viewport.h / 2.),
            ),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-viewport.h))),
            source: gpui::ScrollSource::Pointer,
            touch_phase: gpui::TouchPhase::Moved,
            modifiers: gpui::Modifiers::default(),
        });
        self.settle()?;
        let status = self
            .bounds("panel-status-name")
            .ok_or("Read status after scrolling")?;
        let sample = self
            .bounds("description-list-sample")
            .ok_or("Read summary position")?;
        Ok(crate::description_list::protocol::ScrollEvidence {
            sample_shift: sample.y - sample_before.y,
            status_shift: status.y - status_before.y,
            below_viewport: status.y - viewport.bottom(),
            lower_margin: height - status.bottom(),
            status_height: status.h,
            text: self.0.named_text("panel-status-name"),
        })
    }

    fn change_file(
        &mut self,
        action: crate::description_list::protocol::FileAction,
    ) -> Result<(), String> {
        use crate::description_list::protocol::FileAction;
        self.click(match action {
            FileAction::Stack => "gallery-description-list-vertical",
            FileAction::Border => "gallery-description-list-bordered",
            FileAction::Reset => "gallery-description-list-reset",
        })
    }
    fn file_positions(&mut self) -> [Option<f32>; 3] {
        ["owner", "separator", "size"].map(|key| {
            self.bounds(&format!("gallery-description-list-{key}"))
                .map(|bounds| bounds.y)
        })
    }
    fn find_components(&mut self, query: &str) -> Result<(), String> {
        self.click("catalog-components")?;
        self.type_query("component-search", query)?;
        let viewport = self
            .0
            .named_bounds("component-results-scroll")
            .ok_or("Missing results")?;
        let card = self
            .0
            .named_bounds("DescriptionList")
            .ok_or("Find the visible card")?;
        if !viewport.contains(&card.center()) {
            self.0.scroll_to_offset(
                "component-results-scroll",
                viewport.center().y - card.center().y,
            );
            self.settle()?;
        }
        let target = self
            .0
            .named_bounds("DescriptionList")
            .ok_or("Show the card")?;
        if target.is_empty() || !viewport.contains(&target.center()) {
            return Err(format!("DescriptionList {target:?} outside {viewport:?}"));
        }
        Ok(())
    }
    fn open_card(&mut self) -> Result<(), String> {
        self.click("DescriptionList")
    }
    fn search_sidebar(&mut self, query: &str) -> Result<(), String> {
        self.type_query("panel-side-search", query)
    }
    fn choose_summary(&mut self) -> Result<Navigation, String> {
        let mut rows = Vec::new();
        for key in component_explorer::REFERENCE_PANELS {
            let id = format!("panel-side-{key}");
            if let (Some(bounds), Some(text)) = (self.bounds(&id), self.0.named_text(&id)) {
                rows.push((bounds.y, text));
            }
        }
        rows.sort_by(|a, b| a.0.total_cmp(&b.0));
        let row = "panel-side-DescriptionList";
        self.click(row)?;
        Ok(Navigation {
            results: rows.into_iter().map(|(_, text)| text).collect(),
            selected: if self.0.selected_flag(row) == Some(true) {
                self.0.named_text(row)
            } else {
                None
            },
            retained_query: self
                .0
                .draft_value("panel-side-search")
                .or_else(|| self.0.named_value("panel-side-search")),
            title: self.0.named_text("panel-title"),
            status: self.0.named_text("panel-status-name"),
            body_visible: self
                .bounds("description-list-sample")
                .is_some_and(Rect::occupied),
        })
    }
    fn toggle(&mut self, setting: Setting) -> Result<bool, String> {
        self.click("description-list-options")?;
        self.click(match setting {
            Setting::Vertical => "description-list-vertical",
            Setting::Bordered => "description-list-bordered",
        })?;
        Ok(self.bounds("description-list-vertical").is_some()
            || self.bounds("description-list-bordered").is_some())
    }
    fn options(&mut self) -> Result<[Choice; 2], String> {
        self.click("description-list-options")?;
        let choices = self.choices(["description-list-vertical", "description-list-bordered"]);
        self.0.press_key("escape");
        self.settle()?;
        Ok(choices)
    }
    fn change_size(&mut self, size: Size) -> Result<SizeChange, String> {
        self.click("description-list-size")?;
        let before = self.sizes();
        let key = match size {
            Size::XSmall => "xsmall",
            Size::Small => "small",
            Size::Medium => "medium",
            Size::Large => "large",
        };
        self.click(&format!("description-list-size-{key}"))?;
        self.click("description-list-size")?;
        let after = self.sizes();
        self.0.press_key("escape");
        self.settle()?;
        Ok(SizeChange {
            before,
            after,
            menu_visible: self.bounds("description-list-size-medium").is_some(),
        })
    }
    fn read_summary(&mut self) -> Result<Summary, String> {
        let obsolete = [
            "owner",
            "reset",
            "size-label",
            "size-value",
            "separator-label",
            "sample-icon",
        ]
        .into_iter()
        .map(|key| format!("description-list-{key}"))
        .filter(|id| self.bounds(id).is_some())
        .collect();
        Ok(Summary {
            layout: self.measure_layout()?,
            title: self.reading("panel-title"),
            description: self.reading("panel-description"),
            size: self.reading("description-list-size"),
            options: self.reading("description-list-options"),
            separator: self.reading("description-list-separator"),
            emphasis: self
                .0
                .bold_spans("description-list-description-paragraph-2"),
            paragraphs: [1, 2, 3, 4]
                .map(|n| self.reading(&format!("description-list-description-paragraph-{n}"))),
            obsolete,
            border: self.border(),
            links: self.0.take_link_requests(),
            repository_underlines: self
                .0
                .named_underline_colors("description-list-repository-value")
                .into_iter()
                .map(|rgba| rgba.map(|channel| channel * 255.))
                .collect(),
        })
    }
    fn activate_repository(&mut self) -> Result<Vec<String>, String> {
        self.click("description-list-repository-value")?;
        Ok(self.0.take_link_requests())
    }
}
