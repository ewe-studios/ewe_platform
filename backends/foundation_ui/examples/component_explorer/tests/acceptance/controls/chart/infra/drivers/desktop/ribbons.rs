//! Point at the visible annual nodes and ribbons. Read the painted paths.
use super::{
    flow_name, node_name, plot_name, AnnualReport, Example, Flow, IncomeItem, SimulatedChart,
};
use crate::chart::protocol::{AccountBox, FlowReading};
use gpui::point;
use num_traits::ToPrimitive;

impl SimulatedChart {
    pub(super) fn expose_statements(&mut self) -> Result<FlowReading, String> {
        let report = AnnualReport::Year2025;
        if !self.reveal_plot(Example::Annual(report))? {
            return Err("Missing 2025 statement".into());
        }
        self.read_statement(report)
    }
    pub(super) fn inspect_band(
        &mut self,
        year: AnnualReport,
        link: Option<Flow>,
    ) -> Result<FlowReading, String> {
        let plot = plot_name(Example::Annual(year));
        let id = link.map_or_else(
            || node_name(year, IncomeItem::Automotive),
            |f| flow_name(year, f),
        );
        let points = self
            .host
            .plot_mark_points(&plot, &id)
            .ok_or_else(|| format!("Missing income mark {id}"))?;
        // Opposite corners also bisect the two symmetric cubic curves.
        let a = points.first().ok_or("No upper point")?;
        let b = points.get(2).ok_or("No opposite point")?;
        let target = point((a.x + b.x) / 2., (a.y + b.y) / 2.);
        let viewport = self
            .host
            .named_bounds("panel-detail-scroll")
            .ok_or("Missing chart viewport")?;
        if !viewport.contains(&target) {
            return Err("Income target outside viewport".into());
        }
        self.host.pointer_hover(target);
        self.host.redraw();
        self.host.surface_error().map_or(Ok(()), Err)?;
        self.read_statement(year)
    }
    fn read_statement(&mut self, year: AnnualReport) -> Result<FlowReading, String> {
        let plot = plot_name(Example::Annual(year));
        let other = if year == AnnualReport::Year2025 {
            AnnualReport::Year2024
        } else {
            AnnualReport::Year2025
        };
        let mut nodes = Vec::new();
        for item in IncomeItem::ALL {
            let id = node_name(year, item);
            let points = self
                .host
                .plot_mark_points(&plot, &id)
                .ok_or_else(|| format!("Missing node {id}"))?;
            let a = points.first().ok_or("No upper point")?;
            let b = points.get(2).ok_or("No opposite point")?;
            nodes.push(AccountBox {
                ink: self
                    .host
                    .plot_mark_color(&plot, &id)
                    .ok_or("Missing account ink")?,
                left: a.x.into(),
                top: a.y.into(),
                right: b.x.into(),
                bottom: b.y.into(),
            });
        }
        let mut gradients = Vec::new();
        let mut bands = Vec::new();
        let mut joins = Vec::new();
        for flow in Flow::ALL {
            let id = flow_name(year, flow);
            let color = self
                .host
                .plot_mark_color(&plot, &id)
                .ok_or_else(|| format!("Missing flow {id}"))?;
            let points = self
                .host
                .plot_mark_points(&plot, &id)
                .ok_or("Missing band")?;
            let [start, top, bottom, end] = points.as_slice() else {
                return Err(format!("Incomplete band {id}"));
            };
            let source = f32::from((start.y + end.y) / 2.);
            let target = f32::from((top.y + bottom.y) / 2.);
            let from = nodes
                .iter()
                .zip(IncomeItem::ALL)
                .find(|(node, _)| {
                    node.right.to_bits() == f32::from(start.x).to_bits()
                        && (node.top..=node.bottom).contains(&source)
                })
                .map(|(_, item)| item);
            let to = nodes
                .iter()
                .zip(IncomeItem::ALL)
                .find(|(node, _)| {
                    node.left.to_bits() == f32::from(top.x).to_bits()
                        && (node.top..=node.bottom).contains(&target)
                })
                .map(|(_, item)| item);
            joins.push((flow, from, to));
            gradients.push(self.host.plot_mark_gradient(&plot, &id));
            bands.push((flow, color.to_be_bytes()[3]));
        }
        let scale = self.host.scale_factor();
        let bounds = self
            .host
            .named_bounds(&plot)
            .ok_or("Missing income bounds")?
            .scale(scale);
        let swatches = self
            .host
            .painted_quads()
            .into_iter()
            .filter(|q| {
                bounds.contains(&q.bounds.center()) && q.bounds.size.height == q.bounds.size.width
            })
            .filter_map(|q| q.background.as_solid())
            .map(|c| {
                let c = c.to_rgb();
                u32::from_be_bytes(
                    [c.r, c.g, c.b, c.a]
                        .map(|v| (v * 255.).round().to_u8().expect("Read painted channel")),
                )
            })
            .collect();
        Ok(FlowReading {
            gradients,
            nodes,
            bands,
            joins,
            guide: self.host.plot_guide_label(&plot),
            tooltip: self.host.painted_plot_tooltip(&plot),
            other_tooltip: self
                .host
                .painted_plot_tooltip(&plot_name(Example::Annual(other))),
            swatches,
        })
    }
}
