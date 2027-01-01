//! Keep named cells in one column layout, including grouped headings and totals.
use super::{named, table_row, text, Table};
use alloc::{
    borrow::{Cow, ToOwned},
    format,
    vec::Vec,
};
use core::num::NonZeroUsize;
use foundation_ui_traits::{Html, HtmlText};

/// One named cell. Each cell covers one column unless it declares a larger span.
pub struct TableCell {
    content: Html,
    style: Option<Cow<'static, str>>,
    span: NonZeroUsize,
}

impl TableCell {
    /// Show a text value without an additional wrapper.
    #[must_use]
    pub fn new(name: impl Into<HtmlText>, label: impl Into<HtmlText>) -> Self {
        let mut content = text(label.into());
        content.attributes.push(("id".into(), name.into()));
        Self {
            content,
            span: NonZeroUsize::MIN,
            style: None,
        }
    }

    /// Keep a custom element such as a status tag inside one named cell.
    #[must_use]
    pub fn content(name: impl Into<HtmlText>, child: Html) -> Self {
        let mut content = named("Stack", name, None);
        content
            .attributes
            .push(("axis".into(), "horizontal".into()));
        content.children.push(child);
        Self {
            content,
            span: NonZeroUsize::MIN,
            style: None,
        }
    }

    /// Replace the starting column style when this cell needs different sizing.
    #[must_use]
    pub fn with_cell_style(mut self, style: impl Into<Cow<'static, str>>) -> Self {
        self.style = Some(style.into());
        self
    }

    /// Cover this number of adjacent columns.
    #[must_use]
    pub const fn with_span(mut self, span: NonZeroUsize) -> Self {
        self.span = span;
        self
    }
}

/// A named table row. Its cells must cover exactly the configured columns.
pub struct TableRow {
    name: Cow<'static, str>,
    classes: Cow<'static, str>,
    cells: Vec<TableCell>,
}

impl TableRow {
    /// Create a row in display order.
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        cells: impl IntoIterator<Item = TableCell>,
    ) -> Self {
        Self {
            name: name.into(),
            classes: Cow::Borrowed(""),
            cells: cells.into_iter().collect(),
        }
    }
    /// Supply row appearance, including alternate fills or hover behavior.
    #[must_use]
    pub fn with_utility_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.classes = classes.into();
        self
    }
    fn render(self, columns: &[&str], role: &str) -> Option<Html> {
        if self.name.is_empty() {
            return None;
        }
        let mut row = table_row();
        row.attributes.push(("width".into(), "100%".into()));
        row.attributes.push(("spacing".into(), "0".into()));
        row.attributes.push(("align".into(), "center".into()));
        row.attributes.push(("id".into(), self.name.into()));
        let mut column = 0usize;
        for mut cell in self.cells {
            let span = cell.span.get();
            let style = cell.style.as_deref().unwrap_or(*columns.get(column)?);
            let class=format!("grouped-table-{role} table-column-{column} table-span-{span} {style} grouped-span-{span}");
            cell.content.attributes.push(("class".into(), class.into()));
            row.children.push(cell.content);
            column = column.checked_add(span)?;
        }
        if column != columns.len() {
            return None;
        }
        if let Some((_, classes)) = row
            .attributes
            .iter_mut()
            .find(|(name, _)| name.name() == Some("class"))
        {
            *classes = format!("{} {}", classes.as_ref(), self.classes).into();
        }
        Some(row)
    }
}

impl<const COLUMNS: usize> Table<COLUMNS> {
    /// Render named rows with the same column styles for the headings and body.
    /// A cell uses the first covered column's style and a class for its span.
    /// Supply a final grouped row for a total. Return no table for an incomplete row.
    pub fn render_grouped(
        &self,
        header_name: &str,
        header_classes: &str,
        columns: [&str; COLUMNS],
        rows: impl IntoIterator<Item = TableRow>,
    ) -> Option<Html> {
        let headings = if let Some(groups) = &self.grouped_headers {
            groups
                .iter()
                .map(|group| {
                    let mut cell = TableCell::new(group.name.clone(), group.label.clone())
                        .with_span(group.span);
                    if let Some(style) = &group.style {
                        cell = cell.with_cell_style(style.clone());
                    }
                    cell
                })
                .collect::<Vec<_>>()
        } else {
            self.headers
                .iter()
                .enumerate()
                .map(|(index, label)| {
                    let mut cell = TableCell::new(format!("{header_name}-{index}"), label.clone());
                    if let Some(styles) = &self.header_styles {
                        cell = cell.with_cell_style(styles[index].clone());
                    }
                    cell
                })
                .collect()
        };
        let mut grid = named("Stack", self.name.clone(), Some(self.caption.clone()));
        let classes = if self.bordered {
            "static-table grouped-table grouped-table-bordered"
        } else {
            "static-table grouped-table"
        };
        grid.attributes.push(("class".into(), classes.into()));
        grid.attributes.push(("width".into(), "100%".into()));
        grid.attributes.push(("spacing".into(), "0".into()));
        grid.children.push(
            TableRow::new(header_name.to_owned(), headings)
                .with_utility_classes(header_classes.to_owned())
                .render(&columns, "head")?,
        );
        for row in rows {
            grid.children.push(row.render(&columns, "cell")?);
        }
        Some(grid)
    }
}
