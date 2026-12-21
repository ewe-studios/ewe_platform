//! Observe the node boxes and the text that the desktop actually paints.
use super::{node_name, plot_name, AnnualReport, ChartPanel, Example, IncomeItem, SimulatedChart};
use crate::chart::protocol::{AccountLabel, AccountLines, IncomePage, Motion};
use gpui::{px, size};
use std::time::Duration;

impl SimulatedChart {
    pub(super) fn appearances(&mut self) -> Result<Vec<IncomePage>, String> {
        let mut pages = self.income_pair()?;
        if !self.host.enter_named("catalog-theme") {
            return Err("Cannot change appearance".into());
        }
        self.host.redraw();
        pages.extend(self.income_pair()?);
        Ok(pages)
    }
    pub(super) fn compact_income(&mut self) -> Result<Vec<IncomePage>, String> {
        self.host.resize(size(px(953.), px(1038.)));
        let mut pages = self.income_pair()?;
        let panel = self
            .host
            .named_bounds("panel-detail-main")
            .ok_or("Missing detail panel")?;
        self.host.resize(size(panel.left() + px(608.), px(1399.)));
        pages.extend(self.income_pair()?);
        Ok(pages)
    }
    pub(super) fn repeated_income(&mut self) -> Result<Vec<IncomePage>, String> {
        let mut pages = self.income_pair()?;
        let chart = Example::Annual(AnnualReport::Year2025);
        self.replay(chart)?;
        self.advance(chart, Duration::from_secs(1))?;
        pages.extend(self.income_pair()?);
        Ok(pages)
    }
    fn income_pair(&mut self) -> Result<Vec<IncomePage>, String> {
        self.settle(Example::Annual(AnnualReport::Year2025), Motion::Normal)?;
        [AnnualReport::Year2025, AnnualReport::Year2024]
            .into_iter()
            .map(|report| self.income_page(report))
            .collect()
    }
    fn income_page(&mut self, report: AnnualReport) -> Result<IncomePage, String> {
        let plot = plot_name(Example::Annual(report));
        let bounds = self.host.named_bounds(&plot).ok_or("Missing plot")?;
        let dark = self.host.is_dark();
        let rect = |name: &str| -> Result<[f32; 4], String> {
            let pts = self
                .host
                .plot_mark_points(&plot, name)
                .ok_or_else(|| format!("Missing {name}"))?;
            let [a, _, b, ..] = pts.as_slice() else {
                return Err(format!("Incomplete bounds on {name}"));
            };
            Ok([
                (a.x - bounds.left()).into(),
                (a.y - bounds.top()).into(),
                (b.x - bounds.left()).into(),
                (b.y - bounds.top()).into(),
            ])
        };
        let mut accounts = Vec::new();
        for item in IncomeItem::ALL {
            let id = node_name(report, item);
            let mut lines = Vec::new();
            for suffix in ["amount", "change", "name"] {
                let key = format!("{id}-{suffix}");
                if let Some(text) = self.host.painted_plot_label(&plot, &key) {
                    let ink = self
                        .host
                        .plot_mark_color(&plot, &key)
                        .ok_or("Missing label color")?;
                    lines.push(AccountLabel {
                        text,
                        ink,
                        rect: rect(&key)?,
                    });
                }
            }
            accounts.push(AccountLines {
                bounds: rect(&id)?,
                lines,
            });
        }
        let mut positions = IncomeItem::ALL
            .into_iter()
            .zip(&accounts)
            .map(|(item, entry)| (item, entry.bounds))
            .collect::<Vec<_>>();
        positions.sort_by(|(_, a), (_, b)| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
        let (visual_order, boxes): (Vec<_>, Vec<_>) = positions.into_iter().unzip();
        let mut column_centers = Vec::new();
        let mut row_gaps = Vec::new();
        for column in boxes.chunk_by(|a, b| a[0].total_cmp(&b[0]).is_eq()) {
            let top = column.first().ok_or("Empty column")?[1];
            let bottom = column.last().ok_or("Empty column")?[3];
            column_centers.push(top.midpoint(bottom));
            row_gaps.extend(column.windows(2).map(|nodes| nodes[1][1] - nodes[0][3]));
        }
        Ok(IncomePage {
            visual_order,
            column_centers,
            row_gaps,
            width: bounds.size.width.into(),
            height: bounds.size.height.into(),
            dark,
            accounts,
        })
    }
}
