use super::{dsl::EditorDiffDsl, protocol::EditorDiffPanel};

pub(super) struct EditorDiffSpec<'a, D> {
    diff: EditorDiffDsl<'a, D>,
}

impl<'a, D: EditorDiffPanel> EditorDiffSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            diff: EditorDiffDsl::new(panel),
        }
    }

    pub(super) async fn showing_line_numbers_preserves_labeled_source_rows(&mut self) {
        self.diff
            .given_the_comparison_starts_with_hidden_line_numbers()
            .await;
        let comparison = self.diff.when_i_toggle_line_numbers().await;
        EditorDiffDsl::<D>::then_line_numbers_are_shown(&comparison);
        EditorDiffDsl::<D>::then_the_labeled_source_columns_align(&comparison);
    }

    pub(super) async fn hiding_line_numbers_preserves_labeled_source_rows(&mut self) {
        self.diff.given_line_numbers_are_shown().await;
        let comparison = self.diff.when_i_toggle_line_numbers().await;
        EditorDiffDsl::<D>::then_line_numbers_are_hidden(&comparison);
        EditorDiffDsl::<D>::then_the_labeled_source_columns_align(&comparison);
    }

    pub(super) async fn scrolling_down_moves_both_sources_under_fixed_headings(&mut self) {
        self.diff
            .given_the_comparison_starts_with_hidden_line_numbers()
            .await;
        let position = self.diff.when_i_scroll_down().await;
        EditorDiffDsl::<D>::then_both_revisions_are_scrolled_down(&position);
        self.diff.then_the_labeled_sources_are_intact().await;
    }

    pub(super) async fn scrolling_up_returns_both_sources_to_the_start(&mut self) {
        self.diff.given_both_revisions_are_scrolled_down().await;
        let position = self.diff.when_i_scroll_up().await;
        EditorDiffDsl::<D>::then_both_revisions_return_to_the_start(&position);
        self.diff.then_the_labeled_sources_are_intact().await;
    }
}
