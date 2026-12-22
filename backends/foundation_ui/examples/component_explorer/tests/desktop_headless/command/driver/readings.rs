//! Capture labels, order and geometry from the rendered page.
use super::{root, Desktop, Palette};
use crate::command::protocol::{Item, Page, Quote, Reading, Section};
use gpui::{Bounds, Pixels};

fn inside(row: Bounds<Pixels>, area: Bounds<Pixels>) -> bool {
    row.left() >= area.left()
        && row.right() <= area.right()
        && row.top() >= area.top()
        && row.bottom() <= area.bottom()
}

impl Desktop {
    fn image(&self, id: &str) -> Option<String> {
        let source = self.host.image_source(id)?;
        source.rsplit('/').next().map(str::to_owned)
    }
    fn text(&mut self, id: &str) -> String {
        self.host.named_text(id).unwrap_or_default()
    }
    fn section(&mut self, base: &str) -> Option<Section> {
        let frame = self.host.named_bounds(&format!("{base}-frame"))?;
        let content = self
            .host
            .named_bounds(&format!("{base}-trigger"))
            .or_else(|| self.host.named_bounds(&format!("{base}-palette")))?;
        Some(Section {
            title: self.text(&format!("{base}-heading")),
            description: self.text(&format!("{base}-description")),
            left: frame.left().into(),
            top: frame.top().into(),
            width: frame.size.width.into(),
            height: frame.size.height.into(),
            content_width: content.size.width.into(),
            center_offset: (content.center().x - frame.center().x).into(),
        })
    }
    fn page(&mut self) -> Page {
        let names = self.host.displayed_descendants("panel-detail-scroll");
        let mut sections: Vec<_> = names
            .iter()
            .filter_map(|(id, _)| {
                let base = id.strip_suffix("-heading")?;
                if base == "command-last" || !base.starts_with("command-") {
                    return None;
                }
                self.section(base)
            })
            .collect();
        sections.sort_by(|a, b| a.top.total_cmp(&b.top));
        let report_gap = self
            .host
            .named_bounds("command-last-frame")
            .zip(self.host.named_bounds("command-stock-frame"))
            .map(|(last, stock)| (last.top() - stock.bottom()).into());
        Page {
            dark: self.host.is_dark(),
            title: self.host.named_text("panel-title"),
            description: self.host.named_text("panel-description"),
            sections,
            last: self.host.named_text("command-last-confirmed"),
            report_count: names
                .iter()
                .filter(|(id, _)| id == "command-last-heading")
                .count(),
            report_description: self.host.named_text("command-last-description"),
            report_gap,
        }
    }
    fn row(&mut self, id: &str, area: Option<Bounds<Pixels>>) -> Item {
        let bounds = self.host.named_bounds(id);
        Item {
            label: self.text(&format!("{id}-label")),
            icon: self.image(&format!("{id}-icon")),
            hint: self.host.named_text(&format!("{id}-hint")),
            selected: self.host.selected_flag(id).unwrap_or_default(),
            enabled: self.host.named_enabled(id),
            checked: self.host.named_bounds(&format!("{id}-check")).is_some(),
            detail: self.host.named_text(&format!("{id}-detail")),
            height: bounds.map_or(0., |b| b.size.height.into()),
            edges: bounds.map(|b| [b.top().into(), b.bottom().into()]),
            visible: bounds
                .zip(area)
                .is_some_and(|(row, list)| inside(row, list)),
        }
    }
    fn quote(&mut self, id: &str) -> Quote {
        let fields = ["symbol", "company", "price", "change"].map(|part| format!("{id}-{part}"));
        let [symbol, company, price, change] = fields
            .each_ref()
            .map(|key| self.host.named_bounds(key).expect("Measure quote field"));
        Quote {
            color: self.host.named_text_color(&fields[3]).and_then(|value| {
                let [_, red, green, blue] = u32::from_str_radix(value.strip_prefix('#')?, 16)
                    .ok()?
                    .to_be_bytes();
                Some([red, green, blue])
            }),
            fields: fields.map(|key| self.text(&key)),
            selected: self.host.selected_flag(id).unwrap_or_default(),
            left_error: (symbol.left() - company.left()).abs().into(),
            right_error: (price.right() - change.right()).abs().into(),
            line_error: (symbol.top() - price.top())
                .abs()
                .max((company.top() - change.top()).abs())
                .into(),
            line_gap: (company.top() - symbol.bottom()).into(),
            column_gap: (price.left().min(change.left()) - company.right().max(symbol.right()))
                .into(),
        }
    }
    pub(super) fn capture(&mut self) -> Reading {
        let base = root(self.palette);
        let palette = format!("{base}-palette");
        let query = format!("{base}-query");
        let area = self.host.named_bounds(&format!("{base}-results"));
        let names = self.host.displayed_descendants(&palette);
        let mut items = Vec::new();
        let mut quotes = Vec::new();
        let mut groups = Vec::new();
        let focus = self.host.focused_name();
        let mut focused_action = None;
        for (id, _) in names {
            if id
                .strip_prefix(&format!("{base}-group-"))
                .is_some_and(|suffix| suffix.parse::<usize>().is_ok())
            {
                groups.push(self.text(&id));
            }
            if id
                .strip_prefix(&format!("{base}-row-"))
                .is_none_or(|suffix| suffix.parse::<usize>().is_err())
            {
                continue;
            }
            if self.palette == Palette::Stock {
                quotes.push(self.quote(&id));
            } else {
                let item = self.row(&id, area);
                if focus.as_ref() == Some(&id) {
                    focused_action = Some(item.label.clone());
                }
                items.push(item);
            }
        }
        let empty_gap = self
            .host
            .named_bounds("command-stock-empty")
            .zip(self.host.named_bounds("command-stock-empty-icon"))
            .map(|(label, icon)| (label.top() - icon.bottom()).into());
        Reading {
            page: self.page(),
            items,
            groups,
            quotes,
            query: self.host.draft_value(&query),
            placeholder: self.host.named_input_placeholder(&query),
            list_offset: self
                .host
                .vertical_scroll_offset(&format!("{base}-results"))
                .map(Into::into),
            outer_offset: self
                .host
                .vertical_scroll_offset("panel-detail-scroll")
                .map(Into::into),
            list_edges: area.map(|b| [b.top().into(), b.bottom().into()]),
            result_height: area.map(|b| b.size.height.into()),
            trigger_focused: focus.as_deref() == Some("command-stock-trigger"),
            search_focused: focus.as_ref() == Some(&query),
            focused_action,
            title: self.host.named_text("command-dialog-title"),
            count: self.host.named_text("command-dialog-count"),
            hints: self.host.named_text("command-dialog-hints"),
            page_top: self
                .host
                .named_bounds(&format!("{base}-frame"))
                .map(|f| f.top().into()),
            height: self
                .host
                .named_bounds(&palette)
                .map(|p| p.size.height.into()),
            busy: self.host.named_bounds("command-stock-loading").is_some(),
            empty: self.host.named_text("command-stock-empty"),
            empty_icon: self.image("command-stock-empty-icon"),
            empty_gap,
        }
    }
}
