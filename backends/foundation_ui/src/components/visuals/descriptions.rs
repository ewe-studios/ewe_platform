//! Group rich values into rows without separating a term from its content.
use super::{DescriptionList, Html, HtmlText, NonZeroUsize, set_text};
use alloc::{borrow::Cow, format, vec, vec::Vec};

/// A named pair with rich content or a blank divider between groups.
#[derive(Clone, Debug)]
pub enum DescriptionItem {
    /// Keep a value with its label across the requested number of columns.
    Field {
        /// Name of the containing cell.
        name: Cow<'static, str>,
        /// Visible term.
        label: HtmlText,
        /// Text, link or other visible content.
        value: Html,
        /// Number of columns occupied by this field.
        span: NonZeroUsize,
    },
    /// Separate adjacent rows without adding text.
    Divider(Cow<'static, str>),
}

impl DescriptionList {
    /// Render named cells with wrapping content and a size utility for spacing.
    #[must_use]
    pub fn render_content(&self, entries: &[DescriptionItem], size: &str) -> Html {
        let class = if self.bordered {
            "description-grid description-outline".into()
        } else {
            format!("description-grid description-gap-{size}")
        };
        let mut frame = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.name.clone().into()),
                ("class".into(), class.into()),
            ],
            false,
        );
        let mut used = 0;
        let columns = if self.mobile { 1 } else { self.columns.get() };
        let mut row = Vec::new();
        for (index, item) in entries.iter().enumerate() {
            match item {
                DescriptionItem::Divider(name) => {
                    if !row.is_empty() {
                        frame
                            .children
                            .push(self.content_row(core::mem::take(&mut row), false));
                    }
                    let class = if self.bordered {
                        "description-band description-fill"
                    } else {
                        "description-band"
                    };
                    let band = Html::view_element(
                        "Stack",
                        vec![
                            ("id".into(), name.clone().into()),
                            ("class".into(), class.into()),
                        ],
                        false,
                    );
                    frame
                        .children
                        .push(self.content_row(vec![band], index + 1 == entries.len()));
                    used = 0;
                }
                DescriptionItem::Field {
                    name,
                    label,
                    value,
                    span,
                } => {
                    let span = span.get().min(columns);
                    if span > columns - used {
                        frame
                            .children
                            .push(self.content_row(core::mem::take(&mut row), false));
                        used = 0;
                    }
                    let percent = span as u128 * 10000 / columns as u128;
                    row.push(self.content_cell(
                        name.clone(),
                        label,
                        value,
                        percent,
                        used == 0,
                        size,
                    ));

                    used += span;
                }
            }
        }
        if !row.is_empty() {
            frame.children.push(self.content_row(row, true));
        }
        frame
    }

    fn content_cell(
        &self,
        name: Cow<'static, str>,
        label: &HtmlText,
        value: &Html,
        percent: u128,
        first: bool,
        size: &str,
    ) -> Html {
        let term_name = format!("{name}-label");
        let width = format!("{}.{:02}%", percent / 100, percent % 100);
        let axis = if self.vertical {
            "vertical"
        } else {
            "horizontal"
        };
        let mut cell = Html::view_element(
            "Stack",
            vec![
                ("id".into(), name.into()),
                ("axis".into(), axis.into()),
                ("align".into(), "stretch".into()),
                ("class".into(), "description-cell".into()),
                ("width".into(), width.into()),
            ],
            false,
        );
        let pad = if self.bordered {
            format!("description-pad-{size}")
        } else {
            format!("description-gap-{size}")
        };
        let label_class = match (self.vertical, self.bordered, first) {
            (true, true, _) => "description-stacked description-fill description-bottom",
            (true, false, _) => "description-stacked",
            (false, false, _) => "description-side",
            (false, true, true) => "description-side description-fill description-right",
            (false, true, false) => {
                "description-side description-fill description-right description-left"
            }
        };
        let mut face = Html::view_element(
            "Stack",
            vec![("class".into(), format!("{label_class} {pad}").into())],
            false,
        );
        let mut term = Html::view_element(
            "Text",
            vec![
                ("id".into(), term_name.into()),
                ("class".into(), "description-term".into()),
            ],
            false,
        );
        set_text(&mut term, label.clone());
        face.children.push(term);
        let body_class = if self.vertical {
            "description-stacked"
        } else {
            "description-content"
        };
        let mut body = Html::view_element(
            "Stack",
            vec![("class".into(), format!("{body_class} {pad}").into())],
            false,
        );
        body.children.push(value.clone());
        cell.children.extend([face, body]);
        cell
    }
    fn content_row(&self, cells: Vec<Html>, last: bool) -> Html {
        let class = if self.bordered && !last {
            "description-row description-bottom"
        } else {
            "description-row"
        };
        let mut row = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("align".into(), "stretch".into()),
                ("class".into(), class.into()),
            ],
            false,
        );
        row.children = cells;
        row
    }
}
