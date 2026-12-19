use super::{
    dsl::EditorDiffDsl,
    protocol::{Edit, EditorDiffPanel, GutterLayout, Pane},
};

pub(super) struct EditorDiffSpec<'a, D> {
    diff: EditorDiffDsl<'a, D>,
}

impl<'a, D: EditorDiffPanel> EditorDiffSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            diff: EditorDiffDsl::new(panel),
        }
    }

    pub(super) async fn checking_the_four_pairs_of_row_fills(&mut self) {
        self.diff.compare_painted_rows().await;
    }

    pub(super) async fn checking_gutter_assets_without_source_text(&mut self) {
        self.diff.check_markers().await;
    }

    pub(super) async fn scrolling_original_preserves_the_modified_schedule_edge(&mut self) {
        self.diff.compare_schedule_edges().await;
        self.diff.check_documents().await;
    }

    // A narrow pane must still expose the end of the line and its full source.
    pub(super) async fn copying_long_source_after_horizontal_scroll(&mut self) {
        self.diff.given_the_gutters_face_the_center().await;
        self.diff.copy_the_scrolled_source().await;
        self.diff.then_the_labeled_sources_are_intact().await;
    }

    pub(super) async fn placing_both_gutters_on_the_left_preserves_source_rows(&mut self) {
        self.diff.given_the_gutters_face_the_center().await;
        let comparison = self
            .diff
            .when_i_change_gutters(GutterLayout::BothLeft)
            .await;
        EditorDiffDsl::<D>::then_both_gutters_are_on_the_left(&comparison);
        EditorDiffDsl::<D>::then_the_labeled_source_columns_align(&comparison);
        self.diff.check_documents().await;
    }

    pub(super) async fn centering_the_gutters_preserves_source_rows(&mut self) {
        self.diff.given_both_gutters_are_on_the_left().await;
        let comparison = self
            .diff
            .when_i_change_gutters(GutterLayout::FacingCenter)
            .await;
        EditorDiffDsl::<D>::then_gutters_face_the_center(&comparison);
        EditorDiffDsl::<D>::then_the_labeled_source_columns_align(&comparison);
        self.diff.check_documents().await;
    }

    pub(super) async fn placing_icons_before_numbers_updates_both_panes(&mut self) {
        self.diff.given_both_gutters_are_on_the_left().await;
        self.diff.check_icon_order((true, true)).await;
        self.diff.when_i_put_icons_before_numbers().await;
        self.diff.check_icon_order((false, false)).await;
        self.diff.when_i_put_icons_before_numbers().await;
        self.diff.check_icon_order((true, true)).await;
    }

    pub(super) async fn editing_original_leaves_both_revisions_intact(&mut self) {
        self.diff.given_the_gutters_face_the_center().await;
        self.diff
            .when_i_attempt_to_edit(Pane::Original, Edit::Type)
            .await;
        self.diff.then_the_labeled_sources_are_intact().await;
    }

    pub(super) async fn editing_modified_leaves_both_revisions_intact(&mut self) {
        self.diff.given_the_gutters_face_the_center().await;
        self.diff
            .when_i_attempt_to_edit(Pane::Modified, Edit::Type)
            .await;
        self.diff.then_the_labeled_sources_are_intact().await;
    }

    pub(super) async fn scrolling_down_moves_both_sources_under_fixed_headings(&mut self) {
        self.diff.given_the_gutters_face_the_center().await;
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
    pub(super) async fn reading_the_editor_diff_page(&mut self) {
        self.diff.read_page().await;
    }
    pub(super) async fn comparing_all_64_lines_and_four_change_markers(&mut self) {
        self.diff.check_documents().await;
    }
    pub(super) async fn reading_options_before_and_after_changes(&mut self) {
        self.diff.read_options(true, false).await;
        self.diff
            .when_i_change_gutters(GutterLayout::BothLeft)
            .await;
        self.diff.read_options(false, false).await;
        self.diff.when_i_put_icons_before_numbers().await;
        self.diff.read_options(false, true).await;
    }
    pub(super) async fn mirroring_icons_uses_the_text_edge_for_order(&mut self) {
        self.diff.given_the_gutters_face_the_center().await;
        self.diff.check_icon_order((false, true)).await;
        self.diff.when_i_put_icons_before_numbers().await;
        self.diff.check_icon_order((true, false)).await;
        self.diff.when_i_put_icons_before_numbers().await;
        self.diff.check_icon_order((false, true)).await;
    }
    pub(super) async fn dragging_original_aligns_rows_before_release(&mut self) {
        self.diff.drag(Pane::Original).await;
    }
    pub(super) async fn dragging_modified_returns_to_line_one(&mut self) {
        self.diff.reach_bottom().await;
        self.diff.drag(Pane::Modified).await;
    }
    pub(super) async fn scrolling_modified_stops_at_line_64(&mut self) {
        self.diff.reach_bottom().await;
        self.diff.check_documents().await;
    }
    pub(super) async fn copying_progress_from_original(&mut self) {
        self.diff
            .copy_progress(Pane::Original, "progress: 72.")
            .await;
    }
    pub(super) async fn rejecting_cut_in_original(&mut self) {
        self.diff
            .when_i_attempt_to_edit(Pane::Original, Edit::Cut)
            .await;
        self.diff.then_the_labeled_sources_are_intact().await;
    }
    pub(super) async fn rejecting_delete_in_original(&mut self) {
        self.diff
            .when_i_attempt_to_edit(Pane::Original, Edit::Delete)
            .await;
        self.diff.then_the_labeled_sources_are_intact().await;
    }
    pub(super) async fn rejecting_paste_in_original(&mut self) {
        self.diff
            .when_i_attempt_to_edit(Pane::Original, Edit::Paste)
            .await;
        self.diff.then_the_labeled_sources_are_intact().await;
    }
    pub(super) async fn copying_progress_from_modified(&mut self) {
        self.diff
            .copy_progress(Pane::Modified, "progress: 84.")
            .await;
    }
    pub(super) async fn rejecting_cut_in_modified(&mut self) {
        self.diff
            .when_i_attempt_to_edit(Pane::Modified, Edit::Cut)
            .await;
        self.diff.then_the_labeled_sources_are_intact().await;
    }
    pub(super) async fn rejecting_delete_in_modified(&mut self) {
        self.diff
            .when_i_attempt_to_edit(Pane::Modified, Edit::Delete)
            .await;
        self.diff.then_the_labeled_sources_are_intact().await;
    }
    pub(super) async fn rejecting_paste_in_modified(&mut self) {
        self.diff
            .when_i_attempt_to_edit(Pane::Modified, Edit::Paste)
            .await;
        self.diff.then_the_labeled_sources_are_intact().await;
    }
}
