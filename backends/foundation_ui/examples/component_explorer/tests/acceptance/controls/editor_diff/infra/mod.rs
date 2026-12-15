use super::protocol::{Comparison, EditorDiffPanel, ScrollDirection, ScrollPosition};
use crate::simulated_editor_diff::{
    open, resize, scroll, toggle_line_numbers, GUTTER_STATUS, LINE_NUMBER, MODIFIED_HEADING,
    MODIFIED_LINE, ORIGINAL_HEADING, ORIGINAL_LINE, REVISION_VIEWPORT,
};
use foundation_ui_native::desktop::HeadlessDesktop;
use gpui::Pixels;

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
    async fn comparison(&mut self) -> Comparison {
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
        let viewport = measure(REVISION_VIEWPORT);
        Comparison {
            original_heading: desktop.named_text(ORIGINAL_HEADING),
            modified_heading: desktop.named_text(MODIFIED_HEADING),
            original_source: desktop.named_text(ORIGINAL_LINE),
            modified_source: desktop.named_text(MODIFIED_LINE),
            gutter_status: desktop.named_text(GUTTER_STATUS),
            line_number: desktop
                .named_text(LINE_NUMBER)
                .filter(|text| !text.is_empty()),
            rows_aligned: original.top() == modified.top(),
            columns_labeled_and_separate: original.left() == original_heading.left()
                && modified.left() == modified_heading.left()
                && original.right() < modified.left()
                && modified.right() <= viewport.right(),
        }
    }

    async fn toggle_line_numbers(&mut self) -> bool {
        toggle_line_numbers(&mut self.desktop)
    }

    async fn scroll(&mut self, direction: ScrollDirection) -> ScrollPosition {
        let pixels = match direction {
            ScrollDirection::Down => -96.,
            ScrollDirection::Up => 96.,
        };
        scroll(&mut self.desktop, pixels);
        let current = Layout::read(&self.desktop);
        ScrollPosition {
            original_from_start: current
                .original
                .partial_cmp(&self.start.original)
                .expect("Compare Original row positions"),
            modified_from_start: current
                .modified
                .partial_cmp(&self.start.modified)
                .expect("Compare Modified row positions"),
            aligned: current.original == current.modified,
            original_heading_fixed: current.original_heading == self.start.original_heading,
            modified_heading_fixed: current.modified_heading == self.start.modified_heading,
        }
    }
}
