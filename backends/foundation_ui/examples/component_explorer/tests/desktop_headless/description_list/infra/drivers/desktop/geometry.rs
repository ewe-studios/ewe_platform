//! Measure spacing, visible paint and row membership before the outcome steps.
use super::{Desktop, Layer, Rect};
use crate::description_list::protocol::{
    Border, Column, Field, Label, Layout, Paragraph, Row, RowRule, Side,
};

impl Rect {
    pub(super) fn occupied(self) -> bool {
        self.w > 0. && self.h > 0.
    }
    fn overlap(self, other: Self) -> f32 {
        self.bottom().min(other.bottom()) - self.y.max(other.y)
    }
    fn outside(self, container: Self) -> f32 {
        (container.x - self.x)
            .max(container.y - self.y)
            .max(self.right() - container.right())
            .max(self.bottom() - container.bottom())
    }
    fn difference(self, other: Self) -> [f32; 4] {
        [
            self.x - other.x,
            self.y - other.y,
            self.w - other.w,
            self.h - other.h,
        ]
    }
    fn contains_center(self, other: Self) -> bool {
        (self.x..=self.right()).contains(&(other.x + other.w / 2.))
            && (self.y..=self.bottom()).contains(&(other.y + other.h / 2.))
    }
}

impl Layer {
    fn clipped(&self) -> bool {
        self.paint.w < self.bounds.w || self.paint.h < self.bounds.h
    }
    fn edge(&self) -> Border {
        let b = self.bounds;
        let p = self.paint;
        let left = p.x - b.x;
        let right = b.right() - p.right();
        let top = p.y - b.y;
        let bottom = b.bottom() - p.bottom();
        if p.w < p.h {
            Border {
                side: if left.abs() < right.abs() {
                    Side::Left
                } else {
                    Side::Right
                },
                thickness: p.w,
                start_difference: top,
                length_difference: p.h - b.h,
                distance: left.abs().min(right.abs()),
            }
        } else {
            Border {
                side: if top.abs() < bottom.abs() {
                    Side::Top
                } else {
                    Side::Bottom
                },
                thickness: p.h,
                start_difference: left,
                length_difference: p.w - b.w,
                distance: top.abs().min(bottom.abs()),
            }
        }
    }
}

struct Paint<'a> {
    backgrounds: Vec<&'a Layer>,
    edges: Vec<&'a Layer>,
}

impl<'a> Paint<'a> {
    fn inspect(layers: &'a [Layer]) -> Self {
        let (edges, backgrounds): (Vec<_>, Vec<_>) =
            layers.iter().partition(|layer| layer.clipped());
        Self {
            edges,
            backgrounds: backgrounds
                .into_iter()
                .filter(|l| {
                    l.fill
                        .is_some_and(|color| color[..3].iter().any(|channel| *channel < 255.))
                })
                .collect(),
        }
    }
    fn label(&self, cell: Rect, term: Rect) -> Option<Label> {
        let face = self
            .backgrounds
            .iter()
            .find(|layer| layer.bounds.contains_center(term))?
            .bounds;
        let borders = self
            .edges
            .iter()
            .filter(|layer| {
                layer
                    .bounds
                    .difference(face)
                    .iter()
                    .all(|delta| delta.abs() < f32::EPSILON)
            })
            .map(|layer| layer.edge())
            .collect();
        Some(Label {
            left: face.x,
            top: face.y,
            width: face.w,
            height: face.h,
            left_inset: face.x - cell.x,
            width_difference: face.w - cell.w,
            borders,
        })
    }
    fn row_rules(&self, frame: Rect, top: f32) -> Vec<RowRule> {
        self.edges
            .iter()
            .map(|layer| layer.paint)
            .map(|p| RowRule {
                thickness: p.h,
                left_inset: p.x - frame.x,
                width_difference: frame.w - p.w,
                distance: top - p.bottom(),
            })
            .collect()
    }
}
struct Cell {
    area: Rect,
    title: Option<String>,
}
fn rows(mut cells: Vec<Cell>, frame: Rect, paint: &Paint<'_>) -> (Vec<Row>, f32) {
    cells.sort_by(|a, b| a.area.y.total_cmp(&b.area.y));
    let mut groups: Vec<Vec<Cell>> = Vec::new();
    for cell in cells {
        if let Some(row) = groups
            .last_mut()
            .filter(|group| group.iter().any(|item| item.area.overlap(cell.area) > 0.))
        {
            row.push(cell);
        } else {
            groups.push(vec![cell]);
        }
    }
    let mut bottom = frame.y;
    let mut rows = Vec::new();
    for mut group in groups {
        group.sort_by(|a, b| a.area.x.total_cmp(&b.area.x));
        let first = group[0].area;
        let top = group.iter().map(|item| item.area.y).fold(first.y, f32::min);
        let gap = top - bottom;
        let mut left = frame.x;
        let columns = group
            .into_iter()
            .map(|item| {
                let area = item.area;
                let left_gap = area.x - left;
                left = area.right();
                bottom = bottom.max(area.bottom());
                Column {
                    title: item.title,
                    left_gap,
                    width: area.w,
                    shared_height: area.overlap(first),
                }
            })
            .collect();
        rows.push(Row {
            columns,
            gap,
            rules_above: paint.row_rules(frame, top),
        });
    }
    (rows, frame.bottom() - bottom)
}

impl Desktop {
    fn area(&self, name: &str) -> Result<Rect, String> {
        self.bounds(name)
            .filter(|area| area.occupied())
            .ok_or_else(|| format!("Missing visible area for {name}"))
    }
    fn field(&mut self, key: &str, paint: &Paint<'_>) -> Result<(Cell, Field), String> {
        let name = format!("description-list-{key}");
        let label = format!("{name}-label");
        let value = format!("{name}-value");
        let area = self.area(&name)?;
        let a = self.area(&label)?;
        let b = self.area(&value)?;
        let title = self.reading(&label);
        let cell = Cell {
            area,
            title: title.text.clone(),
        };
        Ok((
            cell,
            Field {
                name: title,
                value: self.reading(&value),
                icon: self.bounds(&format!("{name}-icon")).is_some(),
                top: area.y,
                clip: a.outside(area).max(b.outside(area)),
                name_inset: a.x - area.x,
                name_top_inset: a.y - area.y,
                value_inset: b.x - area.x,
                alignment: b.x - a.x,
                vertical_gap: b.y - a.bottom(),
                horizontal_gap: b.x - a.right(),
                overlap: a.overlap(b),
                label: paint.label(area, a),
            },
        ))
    }
    fn paragraphs(&self) -> Result<Vec<Paragraph>, String> {
        let container = self.area("description-list-description-value")?;
        let mut bottom = container.y;
        let mut blocks = Vec::new();
        for index in 1..=4 {
            let Some(block) =
                self.bounds(&format!("description-list-description-paragraph-{index}"))
            else {
                break;
            };
            blocks.push(Paragraph {
                gap: block.y - bottom,
                right_margin: container.right() - block.right(),
                lower_margin: container.bottom() - block.bottom(),
            });
            bottom = block.bottom();
        }
        Ok(blocks)
    }
    pub(super) fn measure_layout(&mut self) -> Result<Layout, String> {
        let frame = self.area("description-list-sample")?;
        let body = self.area("panel-detail-main")?;
        let title = self.area("panel-title")?;
        let intro = self.area("panel-description")?;
        let size = self.area("description-list-size")?;
        let options = self.area("description-list-options")?;
        let band = self.area("description-list-separator")?;
        let layers = self.layers()?;
        let paint = Paint::inspect(&layers);
        let mut cells = vec![Cell {
            area: band,
            title: self.0.named_text("description-list-separator"),
        }];
        let mut fields = Vec::new();
        for key in [
            "name",
            "description",
            "version",
            "license",
            "author",
            "repository",
            "category",
            "platform",
        ] {
            let (cell, field) = self.field(key, &paint)?;
            fields.push(field);
            cells.push(cell);
        }
        let (rows, lower_margin) = rows(cells, frame, &paint);
        Ok(Layout {
            left: frame.x,
            top: frame.y,
            width: frame.w,
            height: frame.h,
            center_offset: frame.x + frame.w / 2. - body.x - body.w / 2.,
            lower_margin,
            title_gap: intro.y - title.bottom(),
            intro_gap: size.y - intro.bottom(),
            button_offset: options.y - size.y,
            button_gap: options.x - size.right(),
            toolbar_gap: frame.y - options.bottom(),
            size_left: size.x,
            size_top: size.y,
            size_height: size.h,
            options_left: options.x,
            options_right: options.right(),
            options_bottom: options.bottom(),
            separator_top: band.y,
            separator_height: band.h,
            separator_fill: paint
                .backgrounds
                .iter()
                .find(|layer| layer.bounds.contains_center(band))
                .map(|layer| layer.bounds.difference(band)),
            rows,
            fields,
            paragraphs: self.paragraphs()?,
            lines: paint.edges.iter().map(|layer| layer.fill).collect(),
            backgrounds: paint
                .backgrounds
                .iter()
                .filter_map(|layer| layer.fill)
                .collect(),
        })
    }
}
