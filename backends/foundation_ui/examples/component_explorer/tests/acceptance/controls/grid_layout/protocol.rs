#[derive(Clone, Copy)]
pub(super) enum DropCell {
    Occupied,
    Available,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum CardArrangement {
    ActivityBeforeStatusInOneRow,
    StatusBeforeActivityInOneRow,
    StatusAboveActivityInOneColumn,
    Other,
}

pub(super) struct Dashboard {
    pub result: Option<String>,
    pub cards: CardArrangement,
}

pub(super) trait GridLayoutPanel {
    async fn prepare_dashboard(&mut self);
    async fn dashboard(&mut self) -> Dashboard;
    async fn drag_activity(&mut self, cell: DropCell) -> Dashboard;
    async fn focus_column_control(&mut self) -> bool;
    async fn press_enter(&mut self) -> Dashboard;
}
