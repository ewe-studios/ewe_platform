//! Collect the text and edges inside each gallery card as its row changes.
use super::{example_name, SimulatedChart};
use crate::chart::protocol::{
    ChartGeometry, ChartLabel, Detail, GalleryWidth, LabelSet, Layout, PageSize, Reflow, Typeset,
};

fn detail(name: &str) -> Option<Detail> {
    if name.ends_with("-note") {
        Some(Detail::Note)
    } else if name.ends_with("-finding") {
        Some(Detail::Finding)
    } else if name.ends_with("-heading") {
        Some(Detail::Heading)
    } else if name.ends_with("-period") {
        Some(Detail::Period)
    } else if name.contains("-tick-") || name.ends_with("-category") || name.starts_with("-axis-") {
        Some(Detail::Tick)
    } else if name.contains("-swatch-") || name.ends_with("-swatch") || name.ends_with("-ink") {
        Some(Detail::Swatch)
    } else if name.ends_with("-label")
        || name.contains("-label-")
        || name.ends_with("-legend")
        || name.ends_with("-key")
    {
        Some(Detail::Key)
    } else {
        None
    }
}

impl SimulatedChart {
    fn typeset(&self, name: &str) -> Option<Typeset> {
        let layout = self.host.named_label_layout(name)?;
        let lines = layout.line_layouts();
        let first = lines.first()?;
        let font = self
            .host
            .named_label_font(name)
            .map(|font| (font.family.to_string(), font.weight.0));
        let mut painted = 0_f32;
        let mut height = 0.;
        for line in &lines {
            let dimensions = line.size(layout.line_height());
            let mut start = 0_f32;
            for wrap in &line.wrap_boundaries {
                let glyph = &line.unwrapped_layout.runs[wrap.run_ix].glyphs[wrap.glyph_ix];
                let next = f32::from(glyph.position.x);
                painted = painted.max(next - start);
                start = next;
            }
            painted = painted.max(f32::from(line.unwrapped_layout.width) - start);
            height += f32::from(dimensions.height);
        }
        Some(Typeset {
            rendered: layout.text(),
            font,
            font_size: first.unwrapped_layout.font_size.into(),
            available: layout.bounds().size.width.into(),
            painted,
            lines_height: height,
        })
    }
    fn card_labels(&mut self, root: &str) -> Result<Vec<ChartLabel>, String> {
        let card = format!("{root}-card");
        let frame = self
            .host
            .named_bounds(&card)
            .ok_or_else(|| format!("Missing {card}"))?;
        let mut labels = Vec::new();
        for (name, _) in self.host.displayed_descendants(&card) {
            let Some(kind) = detail(name.strip_prefix(root).unwrap_or(&name)) else {
                continue;
            };
            let bounds = self
                .host
                .named_bounds(&name)
                .ok_or_else(|| format!("Missing {name}"))?;
            let margin = (bounds.left() - frame.left())
                .min(frame.right() - bounds.right())
                .min(bounds.top() - frame.top())
                .min(frame.bottom() - bounds.bottom());
            labels.push(ChartLabel {
                fit: self.typeset(&name),
                kind,
                text: self.host.named_text(&name),
                width: bounds.size.width.into(),
                height: bounds.size.height.into(),
                clearance: margin.into(),
            });
        }
        Ok(labels)
    }
}
impl Reflow for SimulatedChart {
    fn read_page(&mut self, size: PageSize) -> Result<(Layout, Vec<LabelSet>), String> {
        let width = match size {
            PageSize::Reference => GalleryWidth::Kit,
            PageSize::Wide => GalleryWidth::Panel(1200),
            PageSize::Paired => GalleryWidth::Panel(608),
            PageSize::Single => GalleryWidth::Panel(607),
        };
        let layout = self.arrange_cards(width)?;
        let mut readings = Vec::new();
        for card in &layout.cards {
            let example = card.example.ok_or("Unidentified card")?;
            let root = format!("chart-{}", example_name(example));
            let plot = self
                .host
                .named_bounds(&format!("{root}-plot"))
                .ok_or("Missing chart plot")?;
            let period = self
                .host
                .named_bounds(&format!("{root}-period"))
                .ok_or("Missing chart period")?;
            let finding = self
                .host
                .named_bounds(&format!("{root}-finding"))
                .ok_or("Missing chart finding")?;
            let note = self
                .host
                .named_bounds(&format!("{root}-note"))
                .ok_or("Missing chart note")?;
            let clearance = (plot.top() - period.bottom())
                .min(finding.top() - plot.bottom())
                .min(note.top() - finding.bottom());
            let frame = self
                .host
                .named_bounds(&format!("{root}-card"))
                .ok_or("Missing chart card")?;
            readings.push(LabelSet {
                plot_top: (plot.top() - frame.top()).into(),
                footer_tops: [
                    (finding.top() - frame.top()).into(),
                    (note.top() - frame.top()).into(),
                ],
                plot_height: plot.size.height.into(),
                text_gap: clearance.into(),
                example: card.example,
                labels: self.card_labels(&root)?,
            });
        }
        Ok((layout, readings))
    }
}
