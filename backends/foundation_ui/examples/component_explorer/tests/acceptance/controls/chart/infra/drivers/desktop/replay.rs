//! Measure the painted columns and fixed control without modifying the report.
use super::{plot_name, Example, ReplayControl, ReplayFrame, SimulatedChart};
use crate::chart::protocol::{AnnualCard, AnnualPair, AnnualReport, CandleLabel, Flow, Statement};
use crate::simulated_chart::example_name;

impl SimulatedChart {
    pub(super) fn toolbar(&mut self) -> Option<ReplayControl> {
        let area = self.host.named_bounds("panel-detail-main")?;
        let button = self.host.named_bounds("chart-replay")?;
        let label = self.host.named_bounds("chart-replay-label")?;
        let icon = self.host.named_bounds("chart-replay-icon")?;
        if !area.contains(&button.center()) {
            return None;
        }
        Some(ReplayControl {
            label: self.host.named_text("chart-replay-label"),
            icon: self.host.image_source("chart-replay-icon"),
            icon_leads: icon.right() <= label.left(),
            center: (button.center().x.into(), button.center().y.into()),
        })
    }
    fn span(&self, plot: &str, mark: &str) -> Result<f32, String> {
        let points = self
            .host
            .plot_mark_points(plot, mark)
            .ok_or_else(|| format!("No mark for {plot} {mark}"))?;
        let y = points.iter().map(|p| f32::from(p.y));
        let high = y.clone().reduce(f32::min).ok_or("Empty path")?;
        let low = y.reduce(f32::max).ok_or("Empty path")?;
        let first = points.first().ok_or("Missing baseline")?;
        let next = points.get(1).ok_or("Missing bar tip")?;
        Ok(if first.y > next.y {
            low - high
        } else {
            high - low
        })
    }
    fn devices(&self) -> Result<Vec<f32>, String> {
        let plot = plot_name(Example::StackedBar);
        let mut bars = Vec::new();
        for day in 1..=8 {
            for key in ["desktop", "mobile", "tablet", "watch"] {
                let mark = format!("chart-stacked-{key}-Apr-{day}");
                bars.push(self.span(&plot, &mark)?.abs());
            }
        }
        Ok(bars)
    }
    fn statement(&mut self, year: AnnualReport) -> Result<Statement, String> {
        let example = Example::Annual(year);
        let plot = plot_name(example);
        let bounds = self.host.named_bounds(&plot).ok_or("Missing statement")?;
        let viewport = self
            .host
            .named_bounds("panel-detail-scroll")
            .ok_or("Missing gallery")?;
        if !viewport.contains(&bounds.center()) {
            return Err(format!(
                "Statement outside viewport: {bounds:?} {viewport:?}"
            ));
        }
        let width = f32::from(bounds.size.width);
        let painted = f32::from(
            self.host
                .plot_paint_width(&plot)
                .ok_or("Missing statement paths")?,
        );
        let card = self
            .host
            .named_bounds(&format!("chart-{}-card", example_name(example)))
            .ok_or("Missing statement card")?;
        let mut visible_text = |suffix: &str| {
            let target = format!("chart-{}-{suffix}", example_name(example));
            let text = self
                .host
                .named_bounds(&target)
                .ok_or_else(|| format!("Missing {target}"))?;
            if !viewport.contains(&text.center())
                || !card.contains(&text.center())
                || text.bottom() > card.bottom()
                || text.is_empty()
            {
                return Err(format!("Unreadable {target}: {text:?} in {card:?}"));
            }
            self.host
                .named_text(&target)
                .ok_or_else(|| format!("Missing text for {target}"))
        };
        Ok(Statement {
            heading: visible_text("heading")?,
            period: visible_text("period")?,
            finding: visible_text("finding")?,
            card_height: card.size.height.into(),
            card_visible: card.top() >= viewport.top() && card.bottom() <= viewport.bottom(),
            bottom: card.bottom().into(),
            summary: self.summary(example).ok_or("Missing statement summary")?,
            location: (bounds.left().into(), bounds.top().into()),
            width,
            revealed: painted / width,
        })
    }

    pub(super) fn read_frame(&mut self, chart: Example) -> Result<ReplayFrame, String> {
        if let Some(error) = self.host.surface_error() {
            return Err(error);
        }
        let control = self.toolbar().ok_or("Replay is missing")?;
        let plot = plot_name(chart);
        let bounds = self.host.named_bounds(&plot).ok_or("Missing plot")?;
        let viewport = self
            .host
            .named_bounds("panel-detail-scroll")
            .ok_or("Missing gallery")?;
        let anchor = bounds.center();
        if !viewport.contains(&anchor) {
            return Err(format!(
                "Plot {plot} outside gallery: {bounds:?} {viewport:?}"
            ));
        }
        let offset = self
            .host
            .vertical_scroll_offset("panel-detail-scroll")
            .ok_or("Missing offset")?
            .into();
        let (columns, reports) = if matches!(chart, Example::Annual(_)) {
            (
                Vec::new(),
                vec![
                    self.statement(AnnualReport::Year2025)?,
                    self.statement(AnnualReport::Year2024)?,
                ],
            )
        } else {
            let columns = [
                "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
            ]
            .map(|m| self.span(&plot, &format!("chart-{}-{m}", example_name(chart))))
            .into_iter()
            .collect::<Result<_, _>>()?;
            (columns, Vec::new())
        };
        let (stack, device_row_offset) = if chart == Example::RoundedBar {
            let other = self
                .host
                .named_bounds(&plot_name(Example::StackedBar))
                .ok_or("Missing device plot")?;
            let visible = [other, bounds].into_iter().all(|plot| {
                plot.top() >= viewport.top()
                    && plot.bottom() <= viewport.bottom()
                    && plot.left() >= viewport.left()
                    && plot.right() <= viewport.right()
            });
            (
                self.devices()?,
                visible.then(|| f32::from(other.top() - bounds.top())),
            )
        } else {
            (Vec::new(), None)
        };
        Ok(ReplayFrame {
            control,
            offset,
            location: (anchor.x.into(), anchor.y.into()),
            summary: self.summary(chart).ok_or("Missing summary")?,
            columns,
            reports,
            stack,
            device_row_offset,
            total: self.host.named_text("chart-yearly-net"),
        })
    }
}

impl ReplayFrame {
    pub(in crate::chart) fn relative_heights(&self, reference: &Self) -> Vec<f32> {
        self.columns
            .iter()
            .zip(&reference.columns)
            .map(|(current, full)| current / full)
            .collect()
    }
    pub(in crate::chart) fn scroll_change(&self, reference: &Self) -> f32 {
        (self.offset - reference.offset).abs()
    }
}

impl SimulatedChart {
    pub(super) fn card_bounds(
        &self,
        example: Example,
    ) -> Result<gpui::Bounds<gpui::Pixels>, String> {
        let name = format!("chart-{}-card", example_name(example));
        self.host
            .named_bounds(&name)
            .ok_or_else(|| format!("Missing {name}"))
    }

    pub(super) fn read_card_text(
        &mut self,
        example: Example,
        part: &str,
    ) -> Result<String, String> {
        let key = format!("chart-{}-{part}", example_name(example));
        let viewport = self
            .host
            .named_bounds("panel-detail-scroll")
            .ok_or("Missing gallery")?;
        let text = self
            .host
            .named_bounds(&key)
            .ok_or_else(|| format!("Missing {key}"))?;
        let card = self.card_bounds(example)?;
        if text.is_empty()
            || !viewport.contains(&text.center())
            || !card.contains(&text.center())
        {
            return Err(format!(
                "Unreadable {key}: text={text:?}, viewport={viewport:?}, card={card:?}"
            ));
        }
        self.host
            .named_text(&key)
            .ok_or_else(|| format!("Missing text for {key}"))
    }

    pub(super) fn candle_labels(&mut self) -> Result<Vec<CandleLabel>, String> {
        let mut labels = Vec::new();
        for chart in [
            Example::Candles,
            Example::NarrowCandles,
            Example::WideCandles,
            Example::InsetCandles,
        ] {
            if !self.reveal_plot(chart)? {
                return Err(format!("Cannot reach {chart:?}"));
            }
            let label = CandleLabel {
                title: self.read_card_text(chart, "heading")?,
                variant: self.read_card_text(chart, "period")?,
            };
            labels.push((chart, label));
        }
        let mut positions = Vec::new();
        for (chart, label) in labels {
            let bounds = self.card_bounds(chart)?;
            positions.push((f32::from(bounds.top()), f32::from(bounds.left()), label));
        }
        positions.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)));
        Ok(positions.into_iter().map(|(_, _, label)| label).collect())
    }

    fn annual_card(&mut self, year: AnnualReport) -> Result<AnnualCard, String> {
        let chart = Example::Annual(year);
        let key = format!("chart-{}", example_name(chart));
        let statement = self.statement(year)?;
        let flows = Flow::ALL
            .into_iter()
            .map(|flow| (flow, self.host.named_text(&super::flow_name(year, flow))))
            .collect();
        let images = self
            .host
            .displayed_descendants(&format!("{key}-card"))
            .into_iter()
            .filter_map(|(name, _)| self.host.image_source(&name))
            .collect();
        let lines = ["heading", "period", "plot", "finding", "note"]
            .map(|part| self.host.named_bounds(&format!("{key}-{part}")));
        let [Some(heading), Some(period), Some(plot), Some(headline), Some(note)] = lines else {
            return Err(format!("Missing statement line in {key}"));
        };
        let gaps = [
            f32::from(period.top() - heading.bottom()),
            f32::from(plot.top() - period.bottom()),
            f32::from(headline.top() - plot.bottom()),
            f32::from(note.top() - headline.bottom()),
        ];
        Ok(AnnualCard {
            statement,
            flows,
            images,
            gaps,
            note: self.read_card_text(chart, "note")?,
            headline_weight: self.host.named_font_weight(&format!("{key}-finding")),
            title_weight: self.host.named_font_weight(&format!("{key}-heading")),
        })
    }

    pub(super) fn annual_pair(&mut self) -> Result<AnnualPair, String> {
        let before = self
            .host
            .vertical_scroll_offset("panel-detail-scroll")
            .ok_or("Missing starting position")?;
        self.scroll_to_chart(Example::Annual(AnnualReport::Year2025))
            .ok_or("Missing statement viewport")?;
        let after = self
            .host
            .vertical_scroll_offset("panel-detail-scroll")
            .ok_or("Missing ending position")?;
        let mut reports = [
            self.annual_card(AnnualReport::Year2025)?,
            self.annual_card(AnnualReport::Year2024)?,
        ];
        reports.sort_by(|a, b| a.statement.location.0.total_cmp(&b.statement.location.0));
        let first = self.card_bounds(Example::Annual(AnnualReport::Year2025))?;
        let last = self.card_bounds(Example::InsetCandles)?;
        Ok(AnnualPair {
            row_difference: reports[0].statement.location.1 - reports[1].statement.location.1,
            gap_after_candles: (first.top() - last.bottom()).into(),
            distance_down: (before - after).into(),
            reports,
        })
    }
}

impl SimulatedChart {
    pub(super) fn captions(&mut self) -> Result<crate::chart::protocol::ChartCaptions, String> {
        use crate::chart::protocol::{CaptionStyle, ChartCaptions};
        let mut cards = Vec::new();
        for (target, _) in self.host.displayed_descendants("chart-scroll-body") {
            let Some(key) = target.strip_suffix("-finding") else {
                continue;
            };
            let note = format!("{key}-note");
            let title = self
                .host
                .named_text(&format!("{key}-heading"))
                .ok_or_else(|| format!("Missing title for {key}"))?;
            cards.push(CaptionStyle {
                period: self.host.named_text(&format!("{key}-period")),
                finding: self.host.named_text(&target),
                note: self.host.named_text(&note),
                title,
                weight: self.host.named_font_weight(&target),
                note_weight: self.host.named_font_weight(&note),
                ink: self.host.named_text_color(&target),
                muted: self.host.named_text_color(&note),
            });
        }
        Ok(ChartCaptions {
            dark: self.host.is_dark(),
            cards,
        })
    }
}
