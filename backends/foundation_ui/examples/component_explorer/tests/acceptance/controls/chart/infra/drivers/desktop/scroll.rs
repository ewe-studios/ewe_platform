//! Scroll by wheel and record the headings and painted marks inside the viewport.
use super::{example_name, reveal, Example, SimulatedChart};
use crate::chart::protocol::{
    ChartGeometry, ChartScroll, GalleryWidth, Layout, PaintedRule, RowLabel, RowWalk,
    TrafficTransition,
};
use num_traits::ToPrimitive;

impl SimulatedChart {
    fn chart_offset(&self) -> Result<f32, String> {
        self.host
            .vertical_scroll_offset("panel-detail-scroll")
            .map(f32::from)
            .ok_or_else(|| "Missing gallery offset".to_owned())
    }

    pub(super) fn read_separation(
        &mut self,
        earlier: &str,
        later: &str,
    ) -> Result<Vec<PaintedRule>, String> {
        let before = self
            .host
            .named_bounds(earlier)
            .ok_or("Missing previous group")?;
        let after = self.host.named_bounds(later).ok_or("Missing next group")?;
        let scale = self.host.scale_factor();
        let mut rules = Vec::new();
        for quad in self.host.painted_quads() {
            let Some(color) = quad.background.as_solid() else {
                continue;
            };
            let top = quad.bounds.top().as_f32() / scale;
            let bottom = quad.bounds.bottom().as_f32() / scale;
            if top < f32::from(before.bottom()) || bottom > f32::from(after.top()) || color.a <= 0.
            {
                continue;
            }
            let center = quad.bounds.center().x.as_f32() / scale;
            if center < f32::from(after.left()) || center > f32::from(after.right()) {
                continue;
            }
            let rgb = color.to_rgb();
            let ink = u32::from_be_bytes(
                [rgb.r, rgb.g, rgb.b, rgb.a]
                    .map(|v| (v * 255.).round().to_u8().expect("Read painted channel")),
            );
            rules.push(PaintedRule {
                width: quad.bounds.size.width.as_f32() / scale,
                height: bottom - top,
                above: top - f32::from(before.bottom()),
                below: f32::from(after.top()) - bottom,
                ink,
            });
        }
        Ok(rules)
    }

    fn visible_row_label(&mut self, example: Example) -> Result<RowLabel, String> {
        let title = self.read_card_text(example, "heading")?;
        let period = if matches!(example, Example::Annual(_)) {
            Some(self.read_card_text(example, "period")?)
        } else {
            None
        };
        Ok(RowLabel {
            example,
            title,
            period,
        })
    }
}

impl ChartScroll for SimulatedChart {
    fn scroll_to_traffic(&mut self) -> Result<TrafficTransition, String> {
        let first_title = self.read_card_text(Example::StackedArea, "heading")?;
        let first_period = self.read_card_text(Example::StackedArea, "period")?;
        let before = self.chart_offset()?;
        let pie_visible = self.reveal_plot(Example::Pie)?;
        let plot = super::plot_name(Example::Pie);
        let origin = self
            .host
            .named_bounds(&plot)
            .ok_or("Missing Traffic Sources")?
            .center();
        let wedges = (0..)
            .map_while(|index| self.round_wedge(&plot, &format!("chart-pie-{index}"), origin))
            .collect();
        let gap = self.card_bounds(Example::Pie)?.top()
            - self.card_bounds(Example::StackedArea)?.bottom();
        Ok(TrafficTransition {
            first_title,
            first_period,
            travel: before - self.chart_offset()?,
            gap: gap.into(),
            pie_title: self.round_label("chart-pie-heading"),
            pie_visible,
            wedges,
        })
    }
    fn read_rows(&mut self, width: u16) -> Result<(Layout, RowWalk), String> {
        let layout = self.arrange_cards(GalleryWidth::Panel(width))?;
        let panel = self
            .host
            .named_bounds("panel-detail-main")
            .ok_or("Missing panel")?;
        let mut walk = RowWalk {
            width: panel.size.width.into(),
            rows: Vec::new(),
            positions: Vec::new(),
            rules: Vec::new(),
            dark: self.host.is_dark(),
        };
        for row in layout
            .cards
            .chunk_by(|a, b| a.top.total_cmp(&b.top).is_eq())
        {
            let first = row[0].example.ok_or("Unknown first card")?;
            let target = format!("chart-{}-card", example_name(first));
            reveal(&mut self.host, &target).ok_or_else(|| format!("Cannot reveal {target}"))?;
            walk.positions.push(self.chart_offset()?);
            let labels = row
                .iter()
                .map(|card| self.visible_row_label(card.example.ok_or("Unknown chart")?))
                .collect::<Result<Vec<_>, String>>()?;
            if first == Example::SmoothLine {
                walk.rules = self.read_separation("chart-bar-group", "chart-line-group")?;
            }
            walk.rows.push(labels);
        }
        Ok((layout, walk))
    }
}
