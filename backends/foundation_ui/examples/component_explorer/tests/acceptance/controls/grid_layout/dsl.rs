use super::protocol::{CardArrangement, Dashboard, DropCell, GridLayoutPanel};

pub(super) struct GridLayoutDsl<'a, D> {
    panel: &'a mut D,
    dashboard: Option<Dashboard>,
}

impl<'a, D: GridLayoutPanel> GridLayoutDsl<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            panel,
            dashboard: None,
        }
    }

    pub(super) async fn given_i_can_edit_the_narrow_dashboard(&mut self) {
        self.panel.prepare_dashboard().await;
        self.dashboard = Some(self.panel.dashboard().await);
        self.then_the_cards_stay_in_separate_cells();
    }

    pub(super) async fn given_the_occupied_drop_was_rejected(&mut self) {
        self.given_i_can_edit_the_narrow_dashboard().await;
        self.drop_activity(DropCell::Occupied).await;
        self.then_the_cards_stay_in_separate_cells();
    }

    pub(super) async fn given_activity_moved_and_i_focused_the_column_control(&mut self) {
        self.given_the_occupied_drop_was_rejected().await;
        self.drop_activity(DropCell::Available).await;
        self.then_the_dashboard_reports_a_move();
        assert!(
            self.panel.focus_column_control().await,
            "Focus Toggle one column"
        );
    }

    pub(super) async fn when_i_drag_activity_to_the_occupied_cell(&mut self) {
        self.drop_activity(DropCell::Occupied).await;
    }

    pub(super) async fn when_i_drag_activity_to_the_available_cell(&mut self) {
        self.drop_activity(DropCell::Available).await;
    }

    pub(super) async fn when_i_press_enter(&mut self) {
        self.dashboard = Some(self.panel.press_enter().await);
    }

    pub(super) fn then_the_cards_stay_in_separate_cells(&self) {
        let dashboard = self.observed_dashboard();
        assert_eq!(dashboard.result.as_deref(), Some("Ready"));
        assert_eq!(
            dashboard.cards,
            CardArrangement::ActivityBeforeStatusInOneRow
        );
    }

    pub(super) fn then_the_dashboard_reports_a_move(&self) {
        let dashboard = self.observed_dashboard();
        assert_eq!(dashboard.result.as_deref(), Some("Tile moved"));
        assert_eq!(
            dashboard.cards,
            CardArrangement::StatusBeforeActivityInOneRow
        );
    }

    pub(super) fn then_the_cards_share_one_column_in_separate_rows(&self) {
        assert_eq!(
            self.observed_dashboard().cards,
            CardArrangement::StatusAboveActivityInOneColumn
        );
    }

    async fn drop_activity(&mut self, cell: DropCell) {
        self.dashboard = Some(self.panel.drag_activity(cell).await);
    }

    fn observed_dashboard(&self) -> &Dashboard {
        self.dashboard.as_ref().expect("Read the dashboard")
    }
}
