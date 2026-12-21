//! Translate chart reading and input to the simulated desktop.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{Pixels, Point};

use crate::chart::protocol::{
    AnnualReport, ChartPanel, Example, Flow, GuideKey, IncomeItem, Input, Margins, Preview,
};
use crate::chart_desktop::reveal;
use crate::simulated_chart::{flow_name, node_name, plot_name, summary_name};

#[derive(Clone, Copy)]
pub(crate) enum Viewport {
    Default,
    Narrow,
}

pub(crate) struct SimulatedChart {
    host: HeadlessDesktop,
    pointer_target: Option<Point<Pixels>>,
    viewport: Viewport,
}

impl SimulatedChart {
    pub(crate) async fn setup(server: bool, viewport: Viewport) -> Self {
        Self {
            host: crate::explorer(server).await,
            pointer_target: None,
            viewport,
        }
    }
}

impl ChartPanel for SimulatedChart {
    fn scroll_to_chart(&mut self, example: Example) -> Option<Margins> {
        reveal(&mut self.host, &plot_name(example))
    }

    fn prepare_guide(&mut self, example: Example) -> Result<Margins, String> {
        let margins = self
            .scroll_to_chart(example)
            .ok_or("Missing chart viewport")?;
        self.host
            .focus_named(&plot_name(example))
            .then_some(margins)
            .ok_or_else(|| format!("Cannot focus {example:?}"))
    }
    fn press(&mut self, key: GuideKey) {
        self.host.press_key(match key {
            GuideKey::Home => "home",
            GuideKey::Right => "right",
            GuideKey::Escape => "escape",
        });
    }

    fn dismiss_first_mark(
        &mut self,
        example: Example,
    ) -> Result<crate::chart::protocol::FirstMark, String> {
        let margins = self.prepare_guide(example)?;
        self.press(GuideKey::Home);
        let first = self.guide(example);
        self.pointer_target = self
            .host
            .plot_mark_points(&plot_name(example), "$guide")
            .and_then(|points| points.first().copied());
        self.pointer_target.ok_or("Missing guide coordinates")?;
        self.press(GuideKey::Right);
        self.press(GuideKey::Escape);
        Ok(crate::chart::protocol::FirstMark {
            margins,
            first,
            after_escape: self.guide(example),
        })
    }

    fn revisit_first_mark(&mut self) -> Result<(), String> {
        let target = self.pointer_target.ok_or("No guide location")?;
        self.host.pointer_hover(target);
        self.host.surface_error().map_or(Ok(()), Err)
    }

    fn guide(&mut self, example: Example) -> Option<String> {
        self.host.plot_guide_label(&plot_name(example))
    }

    fn summary(&mut self, example: Example) -> Option<String> {
        self.host.named_text(&summary_name(example))
    }

    fn accessibility_tree(&mut self) -> Option<String> {
        self.host.current_accessibility_tree()
    }

    fn adjustment(&mut self) -> Option<String> {
        self.host.named_text("chart-adjustment")
    }

    fn income_item(&mut self, report: AnnualReport, item: IncomeItem) -> Option<String> {
        self.host.named_text(&node_name(report, item))
    }

    fn report_flow(&mut self, report: AnnualReport, flow: Flow) -> Option<String> {
        self.host.named_text(&flow_name(report, flow))
    }
}

impl crate::chart::protocol::ChartGallery for SimulatedChart {
    fn search_components(&mut self, query: &str) -> Result<Option<String>, String> {
        if !self.host.enter_named("catalog-components") {
            return Err("Cannot open Components".into());
        }
        if !self.host.focus_named("component-search") {
            return Err("Cannot focus the component search".into());
        }
        for key in query.chars() {
            self.host.press_key(&key.to_string());
        }
        self.host.press_key("enter");
        self.host.redraw();
        if let Some(error) = self.host.surface_error() {
            return Err(error);
        }
        Ok(self.host.named_text("gallery-side-Chart"))
    }

    fn preview(&mut self) -> Result<Preview, String> {
        Ok(Preview {
            tuesday: self.host.named_text("gallery-chart-tuesday"),
            summary: self.host.named_text("gallery-chart-visit-summary"),
            accessible: self
                .host
                .current_accessibility_tree()
                .ok_or("No accessibility tree")?,
        })
    }

    fn change_preview(&mut self, input: Input) -> Result<(), String> {
        let name = "gallery-chart-update";
        let button = self
            .host
            .named_bounds(name)
            .ok_or("Missing preview action")?;
        let visible = self
            .host
            .named_bounds("component-results-scroll")
            .ok_or("Missing results")?;
        if !visible.contains(&button.center()) {
            return Err(format!("Preview action {button:?} outside {visible:?}"));
        }
        match input {
            Input::Pointer => {
                self.host.pointer_press(button.center());
                self.host.pointer_release(button.center());
            }
            Input::Keyboard => {
                if !self.host.enter_named(name) {
                    return Err("Could not activate preview action".into());
                }
            }
        }
        self.host.redraw();
        self.host.surface_error().map_or(Ok(()), Err)
    }

    fn reset_preview(&mut self) -> Result<(), String> {
        if !self.host.enter_named("gallery-chart-reset") {
            return Err("Missing Reset in Chart preview".into());
        }
        self.host.redraw();
        self.host.surface_error().map_or(Ok(()), Err)
    }

    fn return_to_gallery(&mut self) -> Result<(), String> {
        if !self.host.enter_named("panel-back") {
            return Err("Missing Back in Chart detail".into());
        }
        self.host.redraw();
        self.host.surface_error().map_or(Ok(()), Err)
    }

    fn open_chart(&mut self) -> Result<crate::chart::protocol::Opening, String> {
        let row = self
            .host
            .named_bounds("gallery-side-Chart")
            .ok_or("Missing Chart row")?;
        let rail = self
            .host
            .named_bounds("gallery-side-scroll")
            .ok_or("Missing gallery sidebar")?;
        if !rail.contains(&row.center()) {
            return Err("Chart is outside the visible sidebar".into());
        }
        self.host.pointer_press(row.center());
        self.host.pointer_release(row.center());
        self.host.redraw();
        if let Some(error) = self.host.surface_error() {
            return Err(error);
        }
        if matches!(self.viewport, Viewport::Narrow) {
            self.host.resize(size(px(640.), px(760.)));
        }
        let plot = plot_name(Example::StackedArea);
        let ordinates = |series| {
            let name = format!("chart-area-stacked-{series}");
            self.host
                .plot_mark_points(&plot, &name)
                .unwrap_or_default()
                .iter()
                .map(|point| f32::from(point.y))
                .collect()
        };
        Ok(crate::chart::protocol::Opening {
            desktop: ordinates("series"),
            mobile: ordinates("mobile"),
            update_present: self.host.named_bounds("chart-update").is_some(),
            reset_present: self.host.named_bounds("chart-reset").is_some(),
            title: self.host.named_text("panel-title"),
            visitors: self.host.named_text(&summary_name(Example::StackedArea)),
        })
    }
}

mod geometry;
