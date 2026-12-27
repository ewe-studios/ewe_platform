//! Compare the rendered summary with the measured light reference.
use crate::description_list::protocol::{Choice, Reading, Side, Size, Summary};

pub(super) const REPOSITORY: &str = "https://github.com/longbridge/gpui-kit";
const PAIRS: [(&str, &str); 8] = [
    ("Name", "GPUI Component"),
    ("Description", ""),
    ("Version", "0.1.0"),
    ("License", "Apache-2.0"),
    ("Author", "Longbridge"),
    ("Repository", REPOSITORY),
    ("Category", "UI, Desktop, Framework"),
    ("This is a long label for Platform", "macOS, Windows, Linux"),
];

fn near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= 1.,
        "Expected {expected}, measured {actual}"
    );
}
impl Reading {
    fn read(&self, text: &str) {
        assert!(self.visible, "Show {text}");
        assert_eq!(self.text.as_deref(), Some(text), "Expected {text}");
    }
}
pub(super) fn choices<const N: usize>(items: &[Choice; N], labels: [(&str, bool); N]) {
    for (choice, (title, checked)) in items.iter().zip(labels) {
        choice.label.read(title);
        assert_eq!(choice.checked, Some(checked), "{title}");
        assert!(
            choice.gap.is_some_and(|gap| gap >= 0.),
            "Menu order at {title}"
        );
    }
}

fn gray(ink: [f32; 4], shade: f32, tolerance: f32) {
    let [red, green, blue, alpha] = ink;
    assert!((alpha - 255.).abs() < f32::EPSILON);
    for channel in [red, green, blue] {
        assert!(
            (channel - shade).abs() <= tolerance,
            "Expected gray {shade}, observed {ink:?}"
        );
    }
}
impl Summary {
    pub(super) fn heading(&self) {
        self.title.read("DescriptionList");
        self.description
            .read("Present labels and values in a structured summary.");
        assert!(self.layout.title_gap >= 0. && self.layout.intro_gap >= 0.);
    }
    fn toolbar(&self, size: Size) {
        self.size.read(&format!("Size: {size:?}"));
        self.options.read("Options");
        near(self.layout.button_gap, 0.);
        near(self.layout.button_offset, 0.);
        near(self.layout.toolbar_gap, 24.);
    }
    pub(super) fn paragraphs(&self) {
        let copy = [
            "UI components for building fantastic desktop application by using GPUI.",
            concat!(
                "Contains a lot of useful UI components, such as Button, Input, Table, ",
                "List, Select, DatePicker ..."
            ),
            "You can easily create your native desktop application by using GPUI Component.",
        ];
        assert_eq!(self.layout.paragraphs.len(), copy.len());
        for ((reading, block), text) in self
            .paragraphs
            .iter()
            .zip(&self.layout.paragraphs)
            .zip(copy)
        {
            reading.read(text);
            assert!(
                block.gap >= 0. && block.right_margin >= -1. && block.lower_margin >= -1.,
                "{block:?}"
            );
        }
        assert!(!self.paragraphs[3].visible);
        assert_eq!(
            self.emphasis.as_ref().expect("Read bold text"),
            &["Button", "Input", "Table", "List", "Select", "DatePicker"]
        );
    }
    pub(super) fn reference_positions(&self) {
        let layout = &self.layout;
        near(layout.left, 338.);
        near(layout.top, 264.);
        near(layout.width, 720.);
        near(layout.height, 382.);
        for (field, (left, top, height)) in layout.fields.iter().zip([
            (339., 265., 34.),
            (339., 300., 162.),
            (339., 463., 34.),
            (578., 463., 34.),
            (818., 463., 34.),
            (339., 507., 60.),
            (818., 507., 60.),
            (339., 568., 77.),
        ]) {
            let face = field.label.as_ref().expect("Show the label background");
            near(face.left, left);
            near(face.top, top);
            near(face.width, 120.);
            near(face.height, height);
            near(field.top, top);
        }
        near(layout.size_left, 934.);
        near(layout.size_top, 216.);
        near(layout.size_height, 24.);
        near(layout.options_left, 1038.);
        near(layout.options_right, 1107.);
        near(layout.options_bottom, 240.);
        near(layout.separator_top, 498.);
    }
    pub(super) fn grid(&self, bordered: bool, size: Size) {
        let layout = &self.layout;
        near(layout.width, 720.);
        near(layout.center_offset, 0.);
        let (edge, one, two, full) = if bordered {
            (1., 239.33333, 478.66666, 718.)
        } else {
            (0., 240., 480., 720.)
        };
        let gap = match size {
            Size::XSmall | Size::Small => 2.,
            Size::Medium => 4.,
            Size::Large => 8.,
        };
        let rows = [
            &[("Name", full)][..],
            &[("Description", full)],
            &[("Version", one), ("License", one), ("Author", one)],
            &[("", full)],
            &[("Repository", two), ("Category", one)],
            &[("This is a long label for Platform", full)],
        ];
        assert_eq!(layout.rows.len(), rows.len());
        for (index, (row, expected)) in layout.rows.iter().zip(rows).enumerate() {
            assert_eq!(row.columns.len(), expected.len(), "Row {index}: {row:?}");
            assert!(row.gap >= -1.);
            if index > 0 && !bordered {
                near(row.gap, gap);
            }
            for (position, (column, (title, width))) in row.columns.iter().zip(expected).enumerate()
            {
                assert_eq!(column.title.as_deref().unwrap_or_default(), *title);
                near(column.left_gap, if position == 0 { edge } else { 0. });
                near(column.width, *width);
                assert!(column.shared_height > 0., "Column {column:?}");
            }
        }
        near(layout.lower_margin, edge);
        near(layout.separator_height, 8.);
        assert!(
            self.separator.text.as_deref().is_none_or(str::is_empty),
            "Separator contains {:?}",
            self.separator.text
        );
    }
    fn rules(&self, vertical: bool, bordered: bool) {
        let layout = &self.layout;
        assert_eq!(self.border, bordered.then_some([1.; 4]));
        if !bordered {
            assert!(
                layout.lines.is_empty(),
                "Internal borders {:?}",
                layout.lines
            );
            assert!(
                layout.backgrounds.is_empty(),
                "Unexpected fills {:?}",
                layout.backgrounds
            );
            return;
        }
        assert_eq!(
            layout.lines.len(),
            if vertical { 13 } else { 16 },
            "Label edges and five row rules"
        );
        for line in &layout.lines {
            gray(line.expect("Solid rule"), 229., 2.);
        }
        assert_eq!(layout.backgrounds.len(), 9, "Eight labels and a separator");
        for ink in &layout.backgrounds {
            gray(*ink, 249., 3.);
        }
        for difference in layout.separator_fill.expect("Show separator fill") {
            near(difference, 0.);
        }
        for field in &layout.fields {
            let face = field.label.as_ref().expect("Show label fill");
            near(face.left_inset, 0.);
            let sides = if vertical {
                near(face.width_difference, 0.);
                &[Side::Bottom][..]
            } else {
                near(face.width, 120.);
                if matches!(
                    field.name.text.as_deref(),
                    Some("License" | "Author" | "Category")
                ) {
                    &[Side::Left, Side::Right]
                } else {
                    &[Side::Right][..]
                }
            };
            for side in sides {
                assert!(
                    face.borders.iter().any(|line| line.side == *side
                        && (line.thickness - 1.).abs() < f32::EPSILON
                        && line.distance <= 1.
                        && line.start_difference.abs() <= 1.
                        && line.length_difference.abs() < f32::EPSILON),
                    "Missing {side:?} for {field:?}"
                );
            }
        }
        for row in layout.rows.iter().skip(1) {
            assert!(
                row.rules_above
                    .iter()
                    .any(|rule| (rule.thickness - 1.).abs() < f32::EPSILON
                        && (rule.left_inset - 1.).abs() <= 1.
                        && (rule.width_difference - 2.).abs() <= 1.
                        && rule.distance.abs() <= 1.),
                "Missing row rule above {:?}",
                row.columns
            );
        }
    }
    pub(super) fn summary(&self, vertical: bool, bordered: bool, size: Size) {
        assert!(
            self.obsolete.is_empty(),
            "Unexpected file controls {:?}",
            self.obsolete
        );
        self.toolbar(size);
        self.grid(bordered, size);
        self.rules(vertical, bordered);
        self.paragraphs();
        let (dx, dy, value_inset) = match (bordered, size) {
            (false, _) => (0., 0., 120.),
            (true, Size::XSmall | Size::Small) => (4., 2., 124.),
            (true, Size::Medium) => (8., 4., 128.),
            (true, Size::Large) => (12., 6., 132.),
        };
        assert_eq!(self.layout.fields.len(), PAIRS.len());
        for (field, (term, value)) in self.layout.fields.iter().zip(PAIRS) {
            field.name.read(term);
            if term == "Description" {
                assert!(field.value.visible);
            } else {
                field.value.read(value);
            }
            assert!(field.clip <= 1., "Clipped {term}: {field:?}");
            near(field.name_inset, dx);
            if vertical {
                assert!(field.vertical_gap >= 0.);
                near(field.alignment, 0.);
            } else {
                near(field.value_inset, value_inset);
                assert!(field.horizontal_gap >= 0. && field.overlap > 0.);
            }
            if term == "Name" {
                near(field.name_top_inset, dy);
            }
            assert!(!field.icon, "Unexpected icon beside {term}");
        }
        assert!(
            self.links.is_empty(),
            "Unexpected navigation {:?}",
            self.links
        );
    }
}
