use super::protocol::{
    Comparison, Edit, EditorDiffPanel, GutterLayout, Options, Pane, Row, ScrollDirection,
    ScrollPosition,
};
use crate::simulated_editor_diff::{
    open, resize, scroll, select_option, CHANGED_MODIFIED_NUMBER, CHANGED_ORIGINAL_NUMBER,
    MODIFIED_CHANGED_LINE, MODIFIED_CHANGE_ICON, MODIFIED_HEADING, MODIFIED_LINE, MODIFIED_NUMBER,
    ORIGINAL_CHANGED_LINE, ORIGINAL_CHANGE_ICON, ORIGINAL_HEADING, ORIGINAL_LINE, ORIGINAL_NUMBER,
    REVISION_VIEWPORT,
};
use foundation_ui_native::desktop::HeadlessDesktop;
use gpui::{point, px, Pixels};
use std::future::{ready, Future};

struct Layout {
    original: Pixels,
    modified: Pixels,
    original_heading: Pixels,
    modified_heading: Pixels,
}

impl Layout {
    fn read(desktop: &HeadlessDesktop) -> Self {
        let top = |name| {
            desktop
                .named_bounds(name)
                .expect("Draw the comparison row")
                .top()
        };
        Self {
            original: top(ORIGINAL_LINE),
            modified: top(MODIFIED_LINE),
            original_heading: top(ORIGINAL_HEADING),
            modified_heading: top(MODIFIED_HEADING),
        }
    }
}

pub(super) struct SimulatedEditorDiff {
    driver: DesktopEditorDiff,
}

pub(super) struct DesktopEditorDiff {
    desktop: HeadlessDesktop,
    start: Layout,
}

impl SimulatedEditorDiff {
    pub(super) async fn setup(server: bool, width: f32) -> Self {
        let mut desktop = open(server).await;
        resize(&mut desktop, width);
        let start = Layout::read(&desktop);
        Self {
            driver: DesktopEditorDiff { desktop, start },
        }
    }

    pub(super) fn driver(&mut self) -> &mut DesktopEditorDiff {
        &mut self.driver
    }
}

impl EditorDiffPanel for DesktopEditorDiff {
    fn marker(&mut self, pane: Pane, line: usize) -> impl Future<Output = Option<String>> {
        let side = match pane {
            Pane::Original => "before",
            Pane::Modified => "after",
        };
        let name = format!("editor-diff-revision-{side}-icon-{}", line - 1);
        let image = self.desktop.image_source(&name);
        assert!(
            self.desktop
                .named_text(&name)
                .unwrap_or_default()
                .is_empty(),
            "A text character cannot replace a gutter image on line {line}"
        );
        if image.is_some() {
            self.reveal(line);
            let bounds = self
                .desktop
                .named_bounds(&name)
                .expect("Measure the gutter image");
            assert!(bounds.size.width > px(0.) && bounds.size.height > px(0.));
            assert_eq!(self.desktop.image_fallback(&name), None);
        }
        ready(image)
    }

    fn row_paint(&mut self, line: usize) -> impl Future<Output = [[u8; 3]; 2]> {
        self.reveal(line);
        let scale = self.desktop.scale_factor();
        let paint = self.desktop.painted_quads();
        ready(["before", "after"].map(|side| {
            let name = format!("editor-diff-revision-{side}-cell-{}", line - 1);
            let cell = self
                .desktop
                .named_bounds(&name)
                .expect("Measure the pane row")
                .scale(scale);
            let mut rgb = [255_u8; 3];
            for quad in &paint {
                let area = quad.bounds;
                if !cell.contains(&area.center())
                    || area.size.height.0 > cell.size.height.0 + scale
                    || area.size.width.0 > cell.size.width.0 + scale
                    || area.size.height.0 <= 2. * scale
                {
                    continue;
                }
                let Some(color) = quad.background.as_solid() else {
                    continue;
                };
                let color: gpui::Rgba = color.into();
                if color.a <= 0. {
                    continue;
                }
                let channels = [color.r, color.g, color.b];
                if area.size.width.0 < cell.size.width.0 - 12. * scale
                    || area.size.height.0 < cell.size.height.0 - scale
                {
                    // The Kit decorates the full row. It adds no colored word blocks.
                    if area.size.width.0 > 2. * scale {
                        assert!(
                            (color.r - color.g).abs() < 0.02 && (color.g - color.b).abs() < 0.02,
                            "Unexpected partial tint on {side} line {line}"
                        );
                    }
                    continue;
                }
                assert!(
                    (area.size.height.0 - 20. * scale).abs() <= scale,
                    "Expected one 20-pixel row on line {line}"
                );
                for (base, channel) in rgb.iter_mut().zip(channels) {
                    *base = num_traits::ToPrimitive::to_u8(
                        &(255. * channel * color.a + f32::from(*base) * (1. - color.a)).round(),
                    )
                    .expect("A blended channel fits in a byte");
                }
            }
            rgb
        }))
    }

    fn schedule_edges(&mut self) -> impl Future<Output = [String; 2]> {
        ready(crate::simulated_editor_diff::schedule_edges(
            &mut self.desktop,
        ))
    }

    fn copy_long_line(&mut self) -> impl Future<Output = (String, String)> {
        ready(crate::simulated_editor_diff::copy_scrolled_source(
            &mut self.desktop,
        ))
    }

    fn comparison(&mut self) -> impl Future<Output = Comparison> {
        let desktop = &mut self.desktop;
        let measure = |name| {
            desktop
                .named_bounds(name)
                .expect("Draw the comparison cell")
        };
        let original = measure(ORIGINAL_LINE);
        let modified = measure(MODIFIED_LINE);
        let original_heading = measure(ORIGINAL_HEADING);
        let modified_heading = measure(MODIFIED_HEADING);
        let original_number = measure(ORIGINAL_NUMBER);
        let modified_number = measure(MODIFIED_NUMBER);
        let viewport = measure(REVISION_VIEWPORT);
        let left_cell = measure("editor-diff-revision-before-cell-0");
        let right_cell = measure("editor-diff-revision-after-cell-0");
        assert_eq!(
            left_cell.size.width, right_cell.size.width,
            "Compare equally wide panes"
        );
        assert_eq!(
            original_heading.left(),
            left_cell.left(),
            "Align the Original heading"
        );
        assert_eq!(
            modified_heading.left(),
            right_cell.left(),
            "Align the Modified heading"
        );
        assert!(
            original.right() <= left_cell.right(),
            "Keep Original in its pane: {original:?} {left_cell:?}"
        );
        assert!(
            modified.right() <= right_cell.right(),
            "Keep Modified in its pane: {modified:?} {right_cell:?}"
        );
        assert_eq!(original_heading.top(), modified_heading.top());
        assert_eq!(original_heading.bottom(), modified_heading.bottom());
        assert!(original_heading.bottom() <= viewport.top());
        assert_eq!(
            right_cell.left() - left_cell.right(),
            px(1.),
            "One central divider"
        );
        for index in [9, 37, 43, 50] {
            let at = |part: &str| {
                desktop
                    .named_bounds(&format!("editor-diff-revision-{part}-{index}"))
                    .expect("Measure marked row")
            };
            let left = at("before");
            let right = at("after");
            assert_eq!(left.top(), right.top());
            assert_eq!(left.size.height, original.size.height);
            assert_eq!(right.size.height, modified.size.height);
            for (side, number, text) in [
                ("before", "line-number", left),
                ("after", "modified-line-number", right),
            ] {
                let mark = at(&format!("{side}-icon"));
                let digits = at(number);
                assert_eq!(mark.center().y, digits.center().y);
                assert_eq!(text.center().y, digits.center().y);
                assert!(mark.right() <= digits.left() || digits.right() <= mark.left());
                assert!(
                    mark.right().max(digits.right()) <= text.left()
                        || mark.left().min(digits.left()) >= text.right()
                );
            }
        }
        ready(Comparison {
            original_heading: desktop.named_text(ORIGINAL_HEADING),
            modified_heading: desktop.named_text(MODIFIED_HEADING),
            original_source: desktop.named_text(ORIGINAL_LINE),
            modified_source: desktop.named_text(MODIFIED_LINE),
            original_change: desktop.named_text(ORIGINAL_CHANGED_LINE),
            modified_change: desktop.named_text(MODIFIED_CHANGED_LINE),
            original_number: desktop.named_text(ORIGINAL_NUMBER),
            modified_number: desktop.named_text(MODIFIED_NUMBER),
            gutters_left: [
                original_number.left() < original.left(),
                modified_number.left() < modified.left(),
            ],
            rows_aligned: original.top() == modified.top(),
            columns_labeled_and_separate: original.left() >= original_heading.left()
                && modified.left() >= modified_heading.left()
                && original.right() < modified.left()
                && modified.right() <= viewport.right(),
        })
    }

    fn change_gutters(&mut self, layout: GutterLayout) -> impl Future<Output = bool> {
        let option = match layout {
            GutterLayout::FacingCenter => "editor-diff-gutters-center",
            GutterLayout::BothLeft => "editor-diff-gutters-left",
        };
        ready(select_option(&mut self.desktop, option))
    }

    fn put_icons_before_numbers(&mut self) -> impl Future<Output = bool> {
        ready(select_option(&mut self.desktop, "editor-diff-icons-before"))
    }

    fn icons_before_numbers(&mut self) -> impl Future<Output = (bool, bool)> {
        let x = |name: &str| {
            self.desktop
                .named_bounds(name)
                .expect("Draw each gutter column")
                .left()
        };
        let original_icon = x(ORIGINAL_CHANGE_ICON);
        let original_number = x(CHANGED_ORIGINAL_NUMBER);
        let modified_icon = x(MODIFIED_CHANGE_ICON);
        let modified_number = x(CHANGED_MODIFIED_NUMBER);
        let order = (
            original_icon < original_number,
            modified_icon < modified_number,
        );
        for index in [37, 43, 50] {
            let column = |part: &str| x(&format!("editor-diff-revision-{part}-{index}"));
            assert_eq!(
                (
                    column("before-icon") < column("line-number"),
                    column("after-icon") < column("modified-line-number")
                ),
                order,
                "Use the same gutter order on line {}",
                index + 1
            );
        }
        ready(order)
    }

    async fn attempt_edit(&mut self, pane: Pane, edit: Edit) {
        let other = match pane {
            Pane::Original => Pane::Modified,
            Pane::Modified => Pane::Original,
        };
        self.select_span(pane, 25, 2);
        let expected = match pane {
            Pane::Original => "72",
            Pane::Modified => "84",
        };
        assert_eq!(self.copy_selection(), expected, "Select the progress value");
        if matches!(edit, Edit::Paste) {
            self.select_span(other, 25, 2);
            assert_eq!(
                self.copy_selection(),
                if expected == "72" { "84" } else { "72" }
            );
            self.select_span(pane, 25, 2);
        }
        self.desktop.press_key(match edit {
            Edit::Type => "x",
            Edit::Delete => "delete",
            Edit::Cut => shortcut("cmd-x", "ctrl-x"),
            Edit::Paste => shortcut("cmd-v", "ctrl-v"),
        });
        self.desktop.redraw();
        assert_eq!(self.desktop.surface_error(), None);
    }

    fn copy_progress(&mut self, pane: Pane) -> impl Future<Output = String> {
        self.select_span(pane, 15, 13);
        ready(self.copy_selection())
    }

    fn rows(&mut self, pane: Pane) -> impl Future<Output = Vec<Row>> {
        let (side, number) = match pane {
            Pane::Original => ("before", "line-number"),
            Pane::Modified => ("after", "modified-line-number"),
        };
        let mut rows = Vec::new();
        for index in 0..=64 {
            let read = |part: &str| format!("editor-diff-revision-{part}-{index}");
            let Some(text) = self.desktop.named_text(&read(side)) else {
                break;
            };
            rows.push(Row {
                text,
                number: self
                    .desktop
                    .named_text(&read(number))
                    .expect("Read the row number"),
                mark: self.desktop.image_source(&read(&format!("{side}-icon"))),
            });
        }
        ready(rows)
    }

    fn headings(&mut self) -> impl Future<Output = [String; 3]> {
        let names = ["panel-title", "panel-description", "editor-diff-options"];
        let [title, description, options, comparison] = [
            names[0],
            names[1],
            names[2],
            "editor-diff-revision-comparison",
        ]
        .map(|name| self.desktop.named_bounds(name).expect("Measure the page"));
        assert_eq!(title.left(), description.left());
        assert!(title.bottom() <= description.top());
        assert!(description.bottom() <= options.top());
        assert_eq!(options.right(), comparison.right());
        assert_eq!(comparison.top() - options.bottom(), px(12.));
        ready(names.map(|name| self.desktop.named_text(name).expect("Read the page")))
    }

    fn options(&mut self) -> impl Future<Output = Options> {
        let desktop = &mut self.desktop;
        assert!(desktop.named_bounds("editor-diff-menu").is_none());
        assert!(desktop.enter_named("editor-diff-options"));
        desktop.redraw();
        let names = [
            "editor-diff-gutters-left",
            "editor-diff-gutters-center",
            "editor-diff-icons-before",
        ];
        let [left, center, icons] =
            names.map(|name| desktop.named_bounds(name).expect("Measure menu items"));
        assert!(left.bottom() <= center.top() && center.bottom() <= icons.top());
        assert_eq!(left.left(), center.left());
        assert_eq!(center.left(), icons.left());
        let tree: serde_json::Value = serde_json::from_str(
            &desktop
                .current_accessibility_tree()
                .expect("Read the open menu"),
        )
        .expect("Decode menu labels");
        let nodes = tree["nodes"].as_object().expect("Read accessible nodes");
        let mut pending = vec![tree["root"].as_str().expect("Read the root")];
        let mut labels = Vec::new();
        while let Some(key) = pending.pop() {
            let node = &nodes[key];
            if let Some(children) = node["children"].as_array() {
                pending.extend(
                    children
                        .iter()
                        .rev()
                        .map(|child| child.as_str().expect("Child key")),
                );
            }
            if let Some(label) = node["aria"]["label"]
                .as_str()
                .filter(|text| !text.is_empty())
            {
                labels.push(label);
            }
        }
        let first = labels
            .iter()
            .position(|s| *s == "Both on left")
            .expect("Find first option");
        assert_eq!(labels.iter().filter(|s| **s == "Gutter layout").count(), 1);
        let result = Options {
            heading: labels[first.checked_sub(1).expect("Read the group heading")].to_string(),
            labels: names.map(|name| desktop.named_text(name).expect("Read menu label")),
            selected: names.map(|name| desktop.selected_flag(name)),
        };
        assert!(desktop.enter_named("editor-diff-options"));
        desktop.redraw();
        assert!(desktop.named_bounds("editor-diff-menu").is_none());
        ready(result)
    }

    fn scroll(
        &mut self,
        direction: ScrollDirection,
        pane: Pane,
    ) -> impl Future<Output = ScrollPosition> {
        let pixels = match direction {
            ScrollDirection::Down => -200.,
            ScrollDirection::Up => 200.,
        };
        scroll(&mut self.desktop, pixels, matches!(pane, Pane::Original));
        ready(self.position())
    }

    fn drag_scrollbar(&mut self, pane: Pane) -> impl Future<Output = ScrollPosition> {
        let viewport = self
            .desktop
            .named_bounds(REVISION_VIEWPORT)
            .expect("Measure the tracks");
        let (start, end) = match pane {
            Pane::Original => {
                let grab = point(viewport.left() + px(1.), viewport.top() + px(8.));
                (grab, point(grab.x, grab.y + px(20.)))
            }
            Pane::Modified => {
                let grab = point(viewport.right() - px(1.), viewport.bottom() - px(8.));
                (grab, point(grab.x, viewport.top()))
            }
        };
        self.desktop.pointer_hover(start);
        self.desktop.pointer_press(start);
        self.desktop.pointer_drag(end);
        self.desktop.redraw();
        let position = self.position();
        self.desktop.pointer_release(end);
        ready(position)
    }

    fn scroll_to_end(&mut self) -> impl Future<Output = (f32, f32)> {
        scroll(&mut self.desktop, -10000., false);
        let bottom = |name| {
            self.desktop
                .named_bounds(name)
                .expect("Measure bottom edge")
                .bottom()
        };
        let edge = bottom(REVISION_VIEWPORT);
        ready((
            f32::from(edge - bottom("editor-diff-revision-before-cell-63")),
            f32::from(edge - bottom("editor-diff-revision-after-cell-63")),
        ))
    }
}

fn shortcut(mac: &'static str, other: &'static str) -> &'static str {
    if cfg!(target_os = "macos") {
        mac
    } else {
        other
    }
}

impl DesktopEditorDiff {
    fn reveal(&mut self, line: usize) {
        let name = format!("editor-diff-revision-before-cell-{}", line - 1);
        let viewport = self
            .desktop
            .named_bounds(REVISION_VIEWPORT)
            .expect("Measure viewport");
        let row = self.desktop.named_bounds(&name).expect("Measure row");
        if row.top() < viewport.top() || row.bottom() > viewport.bottom() {
            scroll(
                &mut self.desktop,
                (viewport.center().y - row.center().y).into(),
                true,
            );
        }
        let visible = self
            .desktop
            .named_bounds(&name)
            .expect("Measure visible row");
        assert!(
            visible.top() >= viewport.top() && visible.bottom() <= viewport.bottom(),
            "Show all of line {line}"
        );
    }

    fn select_span(&mut self, pane: Pane, start: usize, length: usize) {
        let source = match pane {
            Pane::Original => ORIGINAL_CHANGED_LINE,
            Pane::Modified => MODIFIED_CHANGED_LINE,
        };
        let bounds = self.desktop.named_bounds(source).expect("Select line ten");
        let position = point(bounds.left() + px(1.), bounds.center().y);
        self.desktop.pointer_press(position);
        self.desktop.pointer_release(position);
        self.desktop.press_key(shortcut("cmd-left", "home"));
        for _ in 0..start {
            self.desktop.press_key("right");
        }
        for _ in 0..length {
            self.desktop.press_key("shift-right");
        }
    }

    fn copy_selection(&mut self) -> String {
        self.desktop.press_key(shortcut("cmd-c", "ctrl-c"));
        self.desktop
            .clipboard_text()
            .expect("Copy the selected text")
    }

    fn position(&self) -> ScrollPosition {
        let current = Layout::read(&self.desktop);
        ScrollPosition {
            original_from_start: (current.original - self.start.original).into(),
            modified_from_start: (current.modified - self.start.modified).into(),
            aligned: current.original == current.modified,
            original_heading_fixed: current.original_heading == self.start.original_heading,
            modified_heading_fixed: current.modified_heading == self.start.modified_heading,
        }
    }
}
