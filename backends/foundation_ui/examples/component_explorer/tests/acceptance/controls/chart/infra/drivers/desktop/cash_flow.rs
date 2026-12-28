//! Measure the visible cash plot and read the accessibility tree.
use super::{plot_name, summary_name, Example, SimulatedChart};
use crate::chart::protocol::{CashColumn, CashPlot, ChartGeometry, GalleryWidth};

impl SimulatedChart {
    pub(super) fn cash_flow(
        &mut self,
        widths: [u16; 2],
        toggle_theme: bool,
    ) -> Result<Vec<[CashPlot; 2]>, String> {
        self.cash_theme(toggle_theme)?;
        let mut frames = Vec::new();
        for width in widths {
            self.arrange_cards(GalleryWidth::Panel(width))?;
            self.scroll_to_chart(Example::NegativeBar)
                .ok_or("Missing cash plot")?;
            let first = self.cash_plot()?;
            self.host.redraw();
            frames.push([first, self.cash_plot()?]);
        }
        Ok(frames)
    }
    fn cash_plot(&mut self) -> Result<CashPlot, String> {
        let example = Example::NegativeBar;
        let plot = plot_name(example);
        let panel = self
            .host
            .named_bounds("panel-detail-main")
            .ok_or("Missing panel")?;
        let viewport = self
            .host
            .named_bounds("panel-detail-scroll")
            .ok_or("Missing scroll area")?;
        let bounds = self.host.named_bounds(&plot).ok_or("Missing cash flow")?;
        let tree: serde_json::Value = serde_json::from_str(
            &self
                .host
                .current_accessibility_tree()
                .ok_or("Missing accessibility tree")?,
        )
        .map_err(|e| e.to_string())?;
        let labels = tree["nodes"]
            .as_object()
            .ok_or("Missing accessibility nodes")?
            .values()
            .filter_map(|node| node["aria"]["label"].as_str())
            .collect::<std::collections::BTreeSet<_>>();
        let mut columns = Vec::new();
        for (id, _) in self.host.displayed_descendants("chart-bar-negative") {
            let Some(points) = self.host.plot_mark_points(&plot, &id) else {
                continue;
            };
            let [base, end, ..] = points.as_slice() else {
                return Err(format!("Incomplete bar {id}"));
            };
            let reading = self.host.named_text(&id);
            columns.push(CashColumn {
                accessible: reading.as_deref().is_some_and(|s| labels.contains(s)),
                reading,
                origin: (base.y - bounds.top()).into(),
                rise: (base.y - end.y).into(),
            });
        }
        let summary = self.host.named_text(&summary_name(example));
        let heading = self.host.named_text("chart-bar-negative-heading");
        Ok(CashPlot {
            width: panel.size.width.into(),
            dark: self.host.is_dark(),
            accessible: summary.as_deref().is_some_and(|s| labels.contains(s))
                && heading.as_deref().is_some_and(|s| labels.contains(s)),
            heading,
            summary,
            visible: !bounds.is_empty() && bounds.intersect(&viewport) == bounds,
            columns,
        })
    }
}

impl SimulatedChart {
    pub(super) fn cash_theme(&mut self, toggle_theme: bool) -> Result<(), String> {
        if toggle_theme {
            let button = self
                .host
                .named_bounds("catalog-theme")
                .ok_or("Missing theme switch")?;
            if button.is_empty() || !self.host.enter_named("catalog-theme") {
                return Err("Cannot activate Toggle theme".into());
            }
            self.host.redraw();
        }
        Ok(())
    }
    pub(super) fn compare_sign_colors(
        &mut self,
        toggle_theme: bool,
    ) -> Result<crate::chart::protocol::CashColors, String> {
        use crate::chart::protocol::{CashAmount, CashColors};
        self.cash_theme(toggle_theme)?;
        let example = Example::NegativeBar;
        if !self.reveal_plot(example)? {
            return Err("Cannot reveal cash flow".into());
        }
        let plot = plot_name(example);
        let mut amounts = Vec::new();
        let mut keys = Vec::new();
        for (id, _) in self.host.displayed_descendants("chart-bar-negative") {
            if let Some(key) = id.strip_suffix("-key") {
                if let Some(text) = self.round_label(&id) {
                    let bounds = self.host.named_bounds(&id).ok_or("Missing legend label")?;
                    keys.push((
                        bounds.top(),
                        bounds.left(),
                        text,
                        self.swatch_ink(&format!("{key}-swatch")),
                    ));
                }
            }
            if self.host.plot_mark_points(&plot, &id).is_none() {
                continue;
            }
            let label = format!("{id}-value");
            amounts.push(CashAmount {
                mark: self.host.plot_mark_color(&plot, &id),
                label: self.round_label(&label),
                ink: self
                    .host
                    .named_text_color(&label)
                    .map(|s| s.to_ascii_uppercase()),
            });
        }
        keys.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        let legend = keys
            .into_iter()
            .map(|(_, _, label, color)| (label, color))
            .collect();
        let mut guides = Vec::new();
        for month in ["jan", "jun", "aug"] {
            let tip = self.point_inside_mark(example, &format!("chart-bar-negative-{month}"))?;
            guides.push((tip.text, self.host.plot_mark_color(&plot, "$guide-value")));
        }
        Ok(CashColors {
            dark: self.host.is_dark(),
            legend,
            amounts,
            guides,
        })
    }
}
