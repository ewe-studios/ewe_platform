use super::{dsl::GridLayoutDsl, protocol::GridLayoutPanel};

pub(super) struct GridLayoutSpec<'a, D> {
    grid: GridLayoutDsl<'a, D>,
}

impl<'a, D: GridLayoutPanel> GridLayoutSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            grid: GridLayoutDsl::new(panel),
        }
    }

    pub(super) async fn occupied_drop_preserves_separate_cells(&mut self) {
        self.grid.given_i_can_edit_the_narrow_dashboard().await;
        self.grid.when_i_drag_activity_to_the_occupied_cell().await;
        self.grid.then_the_cards_stay_in_separate_cells();
    }

    pub(super) async fn available_drop_moves_activity(&mut self) {
        self.grid.given_the_occupied_drop_was_rejected().await;
        self.grid.when_i_drag_activity_to_the_available_cell().await;
        self.grid.then_the_dashboard_reports_a_move();
    }

    pub(super) async fn enter_reflows_the_moved_cards_to_one_column(&mut self) {
        self.grid
            .given_activity_moved_and_i_focused_the_column_control()
            .await;
        self.grid.when_i_press_enter().await;
        self.grid.then_the_cards_share_one_column_in_separate_rows();
    }
}
