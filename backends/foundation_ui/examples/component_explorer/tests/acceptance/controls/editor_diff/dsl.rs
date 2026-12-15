use std::cmp::Ordering;

use super::protocol::{Comparison, EditorDiffPanel, ScrollDirection, ScrollPosition};

pub(super) struct EditorDiffDsl<'a, D>(&'a mut D);

impl<'a, D: EditorDiffPanel> EditorDiffDsl<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self(panel)
    }

    pub(super) async fn given_the_comparison_starts_with_hidden_line_numbers(&mut self) {
        let comparison = self.0.comparison().await;
        Self::then_the_labeled_source_columns_align(&comparison);
        Self::then_line_numbers_are_hidden(&comparison);
    }

    pub(super) async fn given_line_numbers_are_shown(&mut self) {
        self.given_the_comparison_starts_with_hidden_line_numbers()
            .await;
        let comparison = self.toggle_line_numbers().await;
        Self::then_line_numbers_are_shown(&comparison);
    }

    pub(super) async fn given_both_revisions_are_scrolled_down(&mut self) {
        self.given_the_comparison_starts_with_hidden_line_numbers()
            .await;
        let position = self.0.scroll(ScrollDirection::Down).await;
        Self::then_both_revisions_are_scrolled_down(&position);
    }

    pub(super) async fn when_i_toggle_line_numbers(&mut self) -> Comparison {
        self.toggle_line_numbers().await
    }

    pub(super) async fn when_i_scroll_down(&mut self) -> ScrollPosition {
        self.0.scroll(ScrollDirection::Down).await
    }

    pub(super) async fn when_i_scroll_up(&mut self) -> ScrollPosition {
        self.0.scroll(ScrollDirection::Up).await
    }

    pub(super) fn then_line_numbers_are_shown(comparison: &Comparison) {
        assert_eq!(
            comparison.gutter_status.as_deref(),
            Some("Line numbers shown")
        );
        assert_eq!(comparison.line_number.as_deref(), Some("1"));
    }

    pub(super) fn then_line_numbers_are_hidden(comparison: &Comparison) {
        assert_eq!(
            comparison.gutter_status.as_deref(),
            Some("Line numbers hidden")
        );
        assert_eq!(comparison.line_number, None);
    }

    pub(super) fn then_the_labeled_source_columns_align(comparison: &Comparison) {
        assert_eq!(comparison.original_heading.as_deref(), Some("Original"));
        assert_eq!(comparison.modified_heading.as_deref(), Some("Modified"));
        assert_eq!(
            comparison.original_source.as_deref(),
            Some("Original sample line 1")
        );
        assert_eq!(
            comparison.modified_source.as_deref(),
            Some("Modified sample line 1")
        );
        assert!(comparison.rows_aligned, "The source rows align");
        assert!(
            comparison.columns_labeled_and_separate,
            "Each source has its own labeled column"
        );
    }

    pub(super) fn then_both_revisions_are_scrolled_down(position: &ScrollPosition) {
        assert_eq!(
            position.original_from_start,
            Ordering::Less,
            "Original moves up"
        );
        assert_eq!(
            position.modified_from_start,
            Ordering::Less,
            "Modified moves up"
        );
        Self::then_the_rows_align_and_headings_stay_fixed(position);
    }

    pub(super) fn then_both_revisions_return_to_the_start(position: &ScrollPosition) {
        assert_eq!(
            position.original_from_start,
            Ordering::Equal,
            "Original returns to the start"
        );
        assert_eq!(
            position.modified_from_start,
            Ordering::Equal,
            "Modified returns to the start"
        );
        Self::then_the_rows_align_and_headings_stay_fixed(position);
    }

    pub(super) async fn then_the_labeled_sources_are_intact(&mut self) {
        Self::then_the_labeled_source_columns_align(&self.0.comparison().await);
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

    async fn toggle_line_numbers(&mut self) -> Comparison {
        assert!(
            self.0.toggle_line_numbers().await,
            "Activate Toggle line numbers"
        );
        self.0.comparison().await
    }
}
