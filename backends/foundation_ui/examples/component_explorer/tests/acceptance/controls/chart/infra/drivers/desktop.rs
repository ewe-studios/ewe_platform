//! Translate chart reading and input to the simulated desktop.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{Pixels, Point};

use crate::chart::protocol::{
    AnnualReport, ChartPanel, Example, Flow, GuideKey, IncomeItem, Input, Margins, MonthlyReading,
    PaintedTooltip, Preview,
};
use crate::chart::protocol::{Baseline, Guide, Profiles, Signed};
use crate::chart_desktop::reveal;
use crate::simulated_chart::{example_name, flow_name, node_name, plot_name, summary_name};

#[derive(Clone, Copy)]
pub(crate) enum Viewport {
    Default,
    Narrow,
    Tall,
    Kit,
    PlatformText,
}

pub(crate) struct SimulatedChart {
    host: HeadlessDesktop,

    pointer_target: Option<Point<Pixels>>,
    viewport: Viewport,
}

impl SimulatedChart {
    pub(crate) async fn setup(server: bool, viewport: Viewport) -> Self {
        Self {
            host: {
                let mut host = if matches!(viewport, Viewport::PlatformText) {
                    let (view, core) = crate::catalog(server).await;
                    HeadlessDesktop::open_with_launch_and_platform_text(
                        view,
                        Some(core),
                        size(px(1320.), px(900.)),
                        crate::native_theme().expect("Read Explorer styles"),
                        &crate::launch_assets(),
                        !server,
                    )
                } else {
                    crate::explorer(server).await
                };
                host.set_reduce_motion(true);
                host
            },

            pointer_target: None,
            viewport,
        }
    }
}

impl SimulatedChart {
    fn reveal_plot(&mut self, example: Example) -> Result<bool, String> {
        self.scroll_to_chart(example)
            .map(|m| m.fully_visible())
            .ok_or_else(|| format!("No viewport for {example:?}"))
    }
    fn scroll_to_chart(&mut self, example: Example) -> Option<Margins> {
        reveal(&mut self.host, &plot_name(example))
    }

    fn focus_chart(&mut self, example: Example) -> Result<bool, String> {
        let margins = self
            .scroll_to_chart(example)
            .ok_or("Missing chart viewport")?;
        self.host
            .focus_named(&plot_name(example))
            .then_some(margins.fully_visible())
            .ok_or_else(|| format!("Cannot focus {example:?}"))
    }
    fn press(&mut self, key: GuideKey) {
        self.host.press_key(match key {
            GuideKey::Home => "home",
            GuideKey::Right => "right",
            GuideKey::Escape => "escape",
        });
    }

    fn dismiss(&mut self, example: Example) -> Result<crate::chart::protocol::FirstMark, String> {
        let margins = self.prepare_guide(example)?;
        self.press(GuideKey::Home);
        // Keyboard guides visit the links before the first pointer target.
        if matches!(example, Example::Annual(_)) {
            for _ in Flow::ALL {
                self.press(GuideKey::Right);
            }
        }
        let first = self.guide(example);
        self.pointer_target = self
            .host
            .plot_mark_points(&plot_name(example), "$guide")
            .and_then(|points| points.first().copied());
        self.pointer_target.ok_or("Missing guide coordinates")?;
        self.press(GuideKey::Right);
        self.press(GuideKey::Escape);
        Ok(crate::chart::protocol::FirstMark {
            visible: margins,
            first,
            after_escape: self.guide(example),
        })
    }

    fn revisit(&mut self) -> Result<(), String> {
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

    fn read_guide(&mut self, example: Example, full: bool) -> Guide {
        let mut incomes = Vec::new();
        let mut flows = Vec::new();
        if let Example::Annual(year) = example {
            if full {
                incomes.extend(
                    IncomeItem::ALL
                        .map(|item| (item, self.host.named_text(&node_name(year, item)))),
                );
            }
            flows
                .extend(Flow::ALL.map(|flow| (flow, self.host.named_text(&flow_name(year, flow)))));
        }
        Guide {
            label: self.guide(example),
            summary: if full { self.summary(example) } else { None },
            accessible: if full {
                self.host.current_accessibility_tree()
            } else {
                None
            },
            incomes,
            flows,
        }
    }
}

mod captions;
mod devices;
mod families;
mod replay;
mod ribbons;
use crate::chart::protocol::{Motion, ReplayControl, ReplayFrame};
mod bar_details;
mod bar_motion;
mod hover;
mod monthly;
mod prices;
mod radar;
mod reading;
mod round;
mod scroll;
mod sector_motion;
mod solid;
mod visitors;
impl SimulatedChart {
    fn point_inside_mark(
        &mut self,
        example: Example,
        mark: &str,
    ) -> Result<PaintedTooltip, String> {
        if !self.reveal_plot(example)? {
            return Err(format!("Cannot expose {example:?}"));
        }
        let plot = plot_name(example);
        let points = self
            .host
            .plot_mark_points(&plot, mark)
            .ok_or_else(|| format!("Missing mark {mark}"))?;
        let start = points.first().ok_or("Empty mark")?;
        let (mut left, mut right, mut top, mut bottom) = (start.x, start.x, start.y, start.y);
        for p in &points {
            left = left.min(p.x);
            right = right.max(p.x);
            top = top.min(p.y);
            bottom = bottom.max(p.y);
        }
        self.host
            .pointer_hover(gpui::point((left + right) / 2., (top + bottom) / 2.));
        self.host.surface_error().map_or(Ok(()), Err)?;
        Ok(PaintedTooltip {
            text: self.host.painted_plot_tooltip(&plot),
        })
    }
}

impl ChartPanel for SimulatedChart {
    fn grid_readings(&mut self) -> Result<Vec<crate::chart::protocol::GridReading>, String> {
        use Example::{
            BarFromBottom, BarFromLeft, BarFromRight, BarFromTop, Candles, DiagonalGradient,
            GradientBarFromBottom, GradientBarFromLeft, GradientBarFromRight, GradientBarFromTop,
            InsetCandles, NarrowCandles, NegativeBar, PerBarGradient, RegionalBars, StackedBar,
            WideCandles,
        };
        let mut readings = Vec::new();
        for example in [
            RegionalBars,
            StackedBar,
            BarFromBottom,
            BarFromTop,
            BarFromLeft,
            BarFromRight,
            NegativeBar,
            GradientBarFromBottom,
            GradientBarFromTop,
            GradientBarFromLeft,
            GradientBarFromRight,
            PerBarGradient,
            DiagonalGradient,
            Candles,
            NarrowCandles,
            WideCandles,
            InsetCandles,
        ] {
            if !self.reveal_plot(example)? {
                return Err(format!("Cannot reveal {example:?}"));
            }
            let rect = self
                .host
                .named_bounds(&plot_name(example))
                .ok_or_else(|| format!("Missing {example:?}"))?;
            let vertical = matches!(
                example,
                BarFromLeft | BarFromRight | GradientBarFromLeft | GradientBarFromRight
            );
            let (w, h) = (f32::from(rect.size.width), f32::from(rect.size.height));
            let (extent, span, lines) = if vertical {
                (w, h, self.grid_lines(rect, rect.left(), true))
            } else {
                (h, w, self.horizontal_grid(rect, rect.top()))
            };
            readings.push(crate::chart::protocol::GridReading {
                example,
                extent,
                span,
                lines,
            });
        }
        Ok(readings)
    }

    fn inspect_statement_accounts(&mut self) -> Result<Vec<PaintedTooltip>, String> {
        let mut readings = Vec::new();
        for report in [AnnualReport::Year2025, AnnualReport::Year2024] {
            for item in IncomeItem::ALL {
                readings.push(self.point_to_income(report, item)?);
            }
        }
        Ok(readings)
    }
    fn read_statements(&mut self) -> Result<Vec<crate::chart::protocol::IncomePage>, String> {
        self.appearances()
    }
    fn read_compact_statements(
        &mut self,
    ) -> Result<Vec<crate::chart::protocol::IncomePage>, String> {
        self.compact_income()
    }
    fn replay_statements(&mut self) -> Result<Vec<crate::chart::protocol::IncomePage>, String> {
        self.repeated_income()
    }
    fn point_to_column(&mut self, reading: MonthlyReading) -> Result<PaintedTooltip, String> {
        let (chart, month) = match reading {
            MonthlyReading::JanuarySignups => (Example::RoundedBar, "jan"),
            MonthlyReading::JanuaryRevenue => (Example::Bar, "jan"),
            MonthlyReading::JanuaryNet => (Example::NegativeBar, "jan"),
            MonthlyReading::JuneNet => (Example::NegativeBar, "jun"),
        };
        self.point_inside_mark(chart, &format!("chart-{}-{month}", example_name(chart)))
    }

    fn view_statements(&mut self) -> Result<crate::chart::protocol::FlowReading, String> {
        self.expose_statements()
    }
    fn inspect_automotive(
        &mut self,
        report: AnnualReport,
    ) -> Result<crate::chart::protocol::FlowReading, String> {
        self.inspect_band(report, None)
    }
    fn follow_automotive_link(&mut self) -> Result<crate::chart::protocol::FlowReading, String> {
        self.inspect_band(AnnualReport::Year2025, Some(Flow::AutomotiveRevenue))
    }
    fn inspect_daily_devices(
        &mut self,
    ) -> Result<Vec<crate::chart::protocol::DeviceStack>, String> {
        self.device_week()
    }
    fn point_to_last_device_stack(
        &mut self,
    ) -> Result<crate::chart::protocol::DeviceReading, String> {
        self.inspect_last_stack()
    }
    fn read_device_band(
        &mut self,
        date_strip: bool,
    ) -> Result<crate::chart::protocol::DeviceReading, String> {
        self.inspect_device_band(date_strip)
    }
    fn read_device_legend(
        &mut self,
        narrow: bool,
    ) -> Result<crate::chart::protocol::DeviceLegend, String> {
        self.inspect_device_legend(narrow)
    }
    fn point_to_income(
        &mut self,
        report: AnnualReport,
        item: IncomeItem,
    ) -> Result<PaintedTooltip, String> {
        self.point_inside_mark(Example::Annual(report), &node_name(report, item))
    }

    fn inspect_month(
        &mut self,
        example: Example,
    ) -> Result<crate::chart::protocol::MonthlyCard, String> {
        self.monthly_card(example)
    }
    fn inspect_solid_card(
        &mut self,
        example: Example,
    ) -> Result<crate::chart::protocol::SolidCard, String> {
        self.solid_card(example)
    }
    fn inspect_prices(
        &mut self,
        example: Example,
    ) -> Result<crate::chart::protocol::Prices, String> {
        self.observe_prices(example)
    }

    fn compare_radar_appearances(
        &mut self,
    ) -> Result<[crate::chart::protocol::GridPalette; 2], String> {
        let initial = self.radar_palette()?;
        if !self.host.enter_named("catalog-theme") {
            return Err("Cannot activate Toggle theme".into());
        }
        self.host.redraw();
        Ok([initial, self.radar_palette()?])
    }
    fn inspect_radar_card(
        &mut self,
        example: Example,
    ) -> Result<crate::chart::protocol::RadarCard, String> {
        self.radar_card(example)
    }
    fn point_inside_channel(
        &mut self,
        channel: &str,
    ) -> Result<crate::chart::protocol::ChannelMove, String> {
        self.move_to_channel(channel)
    }
    fn inspect_round_card(
        &mut self,
        example: Example,
    ) -> Result<crate::chart::protocol::RoundCard, String> {
        self.round_card(example)
    }
    fn daily_visits(
        &mut self,
        change_theme: bool,
    ) -> Result<crate::chart::protocol::DailyVisits, String> {
        self.cash_theme(change_theme)?;
        self.observe_days()
    }
    fn inspect_visits(
        &mut self,
        date: &str,
    ) -> Result<crate::chart::protocol::VisitorGuide, String> {
        self.point_to_day(date)
    }
    fn view_candles(&mut self) -> Result<Vec<crate::chart::protocol::CandleLabel>, String> {
        self.candle_labels()
    }
    fn scroll_to_reports(&mut self) -> Result<crate::chart::protocol::AnnualPair, String> {
        self.annual_pair()
    }
    fn compare_captions(&mut self) -> Result<[crate::chart::protocol::ChartCaptions; 2], String> {
        let initial = self.captions()?;
        if !self.host.enter_named("catalog-theme") {
            return Err("Cannot activate Toggle theme".into());
        }
        self.host.redraw();
        Ok([initial, self.captions()?])
    }
    fn replay_visible_chart(
        &mut self,
        example: Example,
        motion: Motion,
    ) -> Result<crate::chart::protocol::FamilyPlayback, String> {
        self.play_visible(example, motion)
    }
    fn replay_control(&mut self) -> Option<ReplayControl> {
        self.toolbar()
    }
    fn settle(&mut self, chart: Example, motion: Motion) -> Result<ReplayFrame, String> {
        self.host
            .set_reduce_motion(matches!(motion, Motion::Reduced));
        if matches!(chart, Example::Annual(_)) {
            let page = self
                .host
                .named_bounds("chart-scroll-body")
                .ok_or("Missing gallery body")?;
            self.host
                .scroll_to_offset("panel-detail-scroll", -page.size.height);
        } else {
            self.scroll_to_chart(chart)
                .ok_or("Cannot reveal the example")?;
        }
        self.advance(chart, std::time::Duration::from_secs(1))
    }
    fn replay(&mut self, chart: Example) -> Result<ReplayFrame, String> {
        let button = self.toolbar().ok_or("Cannot reach Replay")?;
        let at = gpui::point(px(button.center.0), px(button.center.1));
        self.host.pointer_press(at);
        self.host.pointer_release(at);
        self.host.redraw();
        self.read_frame(chart)
    }
    fn advance(
        &mut self,
        chart: Example,
        elapsed: std::time::Duration,
    ) -> Result<ReplayFrame, String> {
        self.host.advance_animation(elapsed);
        self.host.redraw();
        self.read_frame(chart)
    }
    fn prepare_guide(&mut self, example: Example) -> Result<bool, String> {
        self.focus_chart(example)
    }
    fn navigate(&mut self, example: Example, key: GuideKey) -> Guide {
        self.press(key);
        self.read_guide(example, matches!(key, GuideKey::Home))
    }
    fn read_flow(
        &mut self,
        report: AnnualReport,
        flow: Flow,
    ) -> Result<(bool, Option<String>, Guide), String> {
        let example = Example::Annual(report);
        let visible = self.focus_chart(example)?;
        self.press(GuideKey::Home);
        let first = self.guide(example);
        for _ in 0..flow.offset() {
            self.press(GuideKey::Right);
        }
        Ok((visible, first, self.read_guide(example, false)))
    }
    fn dismiss_first_mark(
        &mut self,
        example: Example,
    ) -> Result<crate::chart::protocol::FirstMark, String> {
        self.dismiss(example)
    }
    fn revisit_first_mark(&mut self, example: Example) -> Result<Guide, String> {
        self.revisit()?;
        Ok(self.read_guide(example, false))
    }
    fn view_signed_bars(&mut self) -> Result<Signed, String> {
        self.signed_bars()
    }
    fn compare_profiles(&mut self) -> Result<Profiles, String> {
        self.product_comparison()
    }
}
fn baseline(desktop: &[f32], mobile: &[f32]) -> Option<Baseline> {
    let half = desktop.len() / 2;
    let origin = *desktop.get(half)?;
    if desktop.iter().chain(mobile).any(|n| !n.is_finite()) {
        return None;
    }
    let greatest_deviation = desktop[half..]
        .iter()
        .chain(mobile.get(half..)?)
        .map(|y| (origin - y).abs())
        .reduce(f32::max)?;
    Some(Baseline {
        equal_lengths: desktop.len() == mobile.len(),
        greatest_deviation,
        first_desktop_height: origin - desktop.first()?,
        first_mobile_height: origin - mobile.first()?,
    })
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
        } else if matches!(self.viewport, Viewport::Tall) {
            self.host.resize(size(px(1320.), px(1399.)));
        } else if matches!(self.viewport, Viewport::Kit) {
            self.host.resize(size(px(1141.), px(1399.)));
        }
        let plot = plot_name(Example::StackedArea);
        let ordinates = |series| -> Vec<f32> {
            let name = format!("chart-area-stacked-{series}");
            self.host
                .plot_mark_points(&plot, &name)
                .unwrap_or_default()
                .iter()
                .map(|point| f32::from(point.y))
                .collect()
        };
        Ok(crate::chart::protocol::Opening {
            baseline: baseline(&ordinates("series"), &ordinates("mobile")),
            update_present: self.host.named_bounds("chart-update").is_some(),
            reset_present: self.host.named_bounds("chart-reset").is_some(),
            title: self.host.named_text("panel-title"),
            visitors: self.host.named_text(&summary_name(Example::StackedArea)),
        })
    }
}

mod cash_flow;
mod geometry;
mod reflow;
