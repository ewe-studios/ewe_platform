//! Read the page introduction, scroll through the rows and measure each footer.
use super::{example_name, reveal, Example, SimulatedChart};
use crate::chart::protocol::{Columns, Footer, Introduction, Layout, PageControl, ReadGallery};

impl SimulatedChart {
    fn vertical_gap(&self, first: &str, second: &str) -> Result<f32, String> {
        let bounds = |name: &str| {
            self.host
                .named_bounds(name)
                .filter(|b| !b.is_empty())
                .ok_or_else(|| format!("Cannot measure {name}"))
        };
        Ok((bounds(second)?.top() - bounds(first)?.bottom()).into())
    }
    fn footer(&mut self, example: Example) -> Result<Footer, String> {
        let key = example_name(example);
        Ok(Footer {
            example,
            finding: self.read_card_text(example, "finding")?,
            note: self.read_card_text(example, "note")?,
            gap: self.vertical_gap(
                &format!("chart-{key}-finding"),
                &format!("chart-{key}-note"),
            )?,
        })
    }
}
impl ReadGallery for SimulatedChart {
    fn read_intro(&mut self) -> Result<Introduction, String> {
        let controls = self
            .host
            .displayed_controls("panel-detail-main")
            .into_iter()
            .map(|(editor, label)| {
                if editor {
                    PageControl::Editor(label)
                } else {
                    PageControl::Action(label)
                }
            })
            .collect();
        Ok(Introduction {
            title: self.host.named_text("panel-title"),
            description: self.host.named_text("panel-description"),
            gap: self.vertical_gap("panel-title", "panel-description")?,
            controls,
        })
    }
    fn read_columns(&mut self, layout: &Layout) -> Result<Columns, String> {
        let panel = self
            .host
            .named_bounds("panel-detail-main")
            .ok_or("Missing chart panel")?;
        let mut result = Columns {
            width: panel.size.width.into(),
            dark: self.host.is_dark(),
            footers: Vec::new(),
            breaks: Vec::new(),
        };
        let mut previous = None;
        for row in layout
            .cards
            .chunk_by(|a, b| a.top.total_cmp(&b.top).is_eq())
        {
            let first = row[0].example.ok_or("Unknown card")?;
            let name = example_name(first);
            let card = format!("chart-{name}-card");
            reveal(&mut self.host, &card).ok_or_else(|| format!("Cannot reveal {card}"))?;
            let group = row[0].group.ok_or("Unknown group")?;
            if let Some(earlier) = previous.filter(|g| *g != group) {
                let rules = self.read_separation(
                    &format!("chart-{}-group", example_name(earlier)),
                    &format!("chart-{}-group", example_name(group)),
                )?;
                result.breaks.push((group, rules));
            }
            previous = Some(group);
            for entry in row {
                result
                    .footers
                    .push(self.footer(entry.example.ok_or("Missing chart identity")?)?);
            }
        }
        Ok(result)
    }
}
