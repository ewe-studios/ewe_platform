use super::protocol::{
    Comparison, Edit, EditorDiffPanel, GutterLayout, Pane, ScrollDirection, ScrollPosition,
};

const FIRST_LINE: &str =
    "use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};";

pub(super) struct EditorDiffDsl<'a, D>(&'a mut D);

impl<'a, D: EditorDiffPanel> EditorDiffDsl<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self(panel)
    }

    pub(super) async fn compare_schedule_edges(&mut self) {
        let [before, after] = self.0.schedule_edges().await;
        assert!(
            before.ends_with(r#"it.")),"#),
            "Read the end of line 38: {before:?}"
        );
        assert!(include_str!("modified.txt")
            .lines()
            .nth(37)
            .unwrap()
            .ends_with(&before));
        assert_eq!(
            before, after,
            "Original must leave Modified at the right edge"
        );
    }

    pub(super) async fn copy_the_scrolled_source(&mut self) {
        let (suffix, full_line) = self.0.copy_long_line().await;
        assert!(
            suffix.ends_with("div};"),
            "Reach the right edge of the source: {suffix:?}"
        );
        assert_eq!(full_line, FIRST_LINE);
    }

    pub(super) async fn given_the_gutters_face_the_center(&mut self) {
        let comparison = self.0.comparison().await;
        Self::then_the_labeled_source_columns_align(&comparison);
        Self::then_gutters_face_the_center(&comparison);
    }

    pub(super) async fn given_both_gutters_are_on_the_left(&mut self) {
        self.given_the_gutters_face_the_center().await;
        let comparison = self.when_i_change_gutters(GutterLayout::BothLeft).await;
        Self::then_both_gutters_are_on_the_left(&comparison);
    }

    pub(super) async fn given_both_revisions_are_scrolled_down(&mut self) {
        self.given_the_gutters_face_the_center().await;
        let position = self.when_i_scroll_down().await;
        Self::then_both_revisions_are_scrolled_down(&position);
    }

    pub(super) async fn when_i_change_gutters(&mut self, layout: GutterLayout) -> Comparison {
        assert!(
            self.0.change_gutters(layout).await,
            "Choose a gutter layout"
        );
        self.0.comparison().await
    }

    pub(super) async fn when_i_scroll_down(&mut self) -> ScrollPosition {
        self.0.scroll(ScrollDirection::Down, Pane::Original).await
    }

    pub(super) async fn when_i_scroll_up(&mut self) -> ScrollPosition {
        self.0.scroll(ScrollDirection::Up, Pane::Modified).await
    }

    pub(super) async fn when_i_put_icons_before_numbers(&mut self) {
        assert!(self.0.put_icons_before_numbers().await);
    }

    pub(super) async fn when_i_attempt_to_edit(&mut self, pane: Pane, edit: Edit) {
        self.0.attempt_edit(pane, edit).await;
    }

    pub(super) async fn check_icon_order(&mut self, expected: (bool, bool)) {
        assert_eq!(self.0.icons_before_numbers().await, expected);
        self.then_the_labeled_sources_are_intact().await;
    }

    pub(super) async fn read_page(&mut self) {
        assert_eq!(
            self.0.headings().await,
            [
                "Editor Diff",
                "Compare two source versions with ordinary or center-facing gutters.",
                "Options",
            ]
        );
    }

    pub(super) async fn read_options(&mut self, centered: bool, icons: bool) {
        let menu = self.0.options().await;
        assert_eq!(menu.heading, "Gutter layout");
        assert_eq!(
            menu.labels,
            ["Both on left", "Facing center", "Icons before line numbers"]
        );
        assert_eq!(
            menu.selected,
            [Some(!centered), Some(centered), Some(icons)]
        );
    }

    pub(super) async fn compare_painted_rows(&mut self) {
        for line in 1..=64 {
            let colors = self.0.row_paint(line).await;
            if matches!(line, 10 | 38 | 44 | 51) {
                for (actual, expected) in colors.into_iter().zip([[251, 231, 232], [228, 246, 232]])
                {
                    // Allow small differences from the compressed reference.
                    assert!(
                        actual.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 4),
                        "Wrong row fill on line {line}: {actual:?}, expected {expected:?}"
                    );
                }
            } else {
                for color in colors {
                    let [r, g, b] = color;
                    assert!(
                        r.abs_diff(g) <= 2 && g.abs_diff(b) <= 2,
                        "Unexpected change tint on line {line}: {color:?}"
                    );
                }
            }
        }
    }

    pub(super) async fn check_markers(&mut self) {
        for (pane, asset) in [(Pane::Original, "minus"), (Pane::Modified, "plus")] {
            for line in 1..=64 {
                let expected = matches!(line, 10 | 38 | 44 | 51).then_some(asset);
                assert_eq!(
                    self.0.marker(pane, line).await.as_deref(),
                    expected,
                    "Gutter image on line {line}"
                );
            }
        }
    }

    pub(super) async fn check_documents(&mut self) {
        for (pane, source, symbol) in [
            (Pane::Original, include_str!("original.txt"), "minus"),
            (Pane::Modified, include_str!("modified.txt"), "plus"),
        ] {
            let rows = self.0.rows(pane).await;
            assert_eq!(rows.len(), 64);
            for (index, (row, expected)) in rows.iter().zip(source.lines()).enumerate() {
                let line = index + 1;
                assert_eq!(row.number, line.to_string());
                assert_eq!(row.text, expected, "Source on line {line}");
                let mark = matches!(line, 10 | 38 | 44 | 51).then_some(symbol);
                assert_eq!(row.mark.as_deref(), mark, "Change marker on line {line}");
            }
        }
    }

    pub(super) async fn copy_progress(&mut self, pane: Pane, expected: &str) {
        assert_eq!(self.0.copy_progress(pane).await, expected);
    }

    pub(super) async fn drag(&mut self, pane: Pane) {
        let position = self.0.drag_scrollbar(pane).await;
        Self::then_the_rows_align_and_headings_stay_fixed(&position);
        match pane {
            Pane::Original => assert!(position.original_from_start < 0.),
            Pane::Modified => Self::then_both_revisions_return_to_the_start(&position),
        }
    }

    pub(super) async fn reach_bottom(&mut self) {
        let (left, right) = self.0.scroll_to_end().await;
        assert_eq!(left, right);
        assert_eq!(left, 0., "Line 64 ends at the viewport edge");
    }

    pub(super) fn then_gutters_face_the_center(comparison: &Comparison) {
        assert!(!comparison.original_gutter_left);
        assert!(comparison.modified_gutter_left);
    }

    pub(super) fn then_both_gutters_are_on_the_left(comparison: &Comparison) {
        assert!(comparison.original_gutter_left);
        assert!(comparison.modified_gutter_left);
    }

    pub(super) fn then_the_labeled_source_columns_align(comparison: &Comparison) {
        assert_eq!(
            comparison.original_heading.as_deref(),
            Some("Original · editor_preview.rs")
        );
        assert_eq!(
            comparison.modified_heading.as_deref(),
            Some("Modified · editor_preview.rs")
        );
        assert_eq!(comparison.original_source.as_deref(), Some(FIRST_LINE));
        assert_eq!(comparison.modified_source.as_deref(), Some(FIRST_LINE));
        assert_eq!(
            comparison.original_change.as_deref(),
            Some("        Self { progress: 72. }")
        );
        assert_eq!(
            comparison.modified_change.as_deref(),
            Some("        Self { progress: 84. }")
        );
        assert_eq!(comparison.original_number.as_deref(), Some("1"));
        assert_eq!(comparison.modified_number.as_deref(), Some("1"));
        assert!(comparison.rows_aligned, "The source rows align");
        assert!(
            comparison.columns_labeled_and_separate,
            "Each source has its own labeled column"
        );
    }

    pub(super) fn then_both_revisions_are_scrolled_down(position: &ScrollPosition) {
        assert_eq!(position.original_from_start, -200.0, "Original moves up");
        assert_eq!(position.modified_from_start, -200.0, "Modified moves up");
        Self::then_the_rows_align_and_headings_stay_fixed(position);
    }

    pub(super) fn then_both_revisions_return_to_the_start(position: &ScrollPosition) {
        assert_eq!(
            position.original_from_start, 0.0,
            "Original returns to the start"
        );
        assert_eq!(
            position.modified_from_start, 0.0,
            "Modified returns to the start"
        );
        Self::then_the_rows_align_and_headings_stay_fixed(position);
    }

    pub(super) async fn then_the_labeled_sources_are_intact(&mut self) {
        Self::then_the_labeled_source_columns_align(&self.0.comparison().await);
        self.check_documents().await;
    }

    fn then_the_rows_align_and_headings_stay_fixed(position: &ScrollPosition) {
        assert!(position.aligned, "The scrolled source rows align");
        assert!(
            position.original_heading_fixed,
            "The Original heading stays fixed"
        );
        assert!(
            position.modified_heading_fixed,
            "The Modified heading stays fixed"
        );
    }
}
