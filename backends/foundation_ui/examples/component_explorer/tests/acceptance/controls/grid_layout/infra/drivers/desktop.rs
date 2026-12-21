use super::super::super::protocol::{CardArrangement, Dashboard, DropCell, GridLayoutPanel};
use crate::simulated_grid_layout::{
    drag_to_available_cell, drag_to_occupied_cell, enable_editing, open, resize,
};
use foundation_ui_native::desktop::HeadlessDesktop;
use std::future::{ready, Future};

pub(crate) struct SimulatedGridLayout<const SERVER: bool>(DesktopGridLayout);

pub(crate) struct DesktopGridLayout(HeadlessDesktop);

impl<const SERVER: bool> SimulatedGridLayout<SERVER> {
    pub(crate) async fn setup() -> Self {
        Self(DesktopGridLayout(open(SERVER).await))
    }

    pub(crate) fn driver(&mut self) -> &mut DesktopGridLayout {
        &mut self.0
    }
}

impl GridLayoutPanel for DesktopGridLayout {
    async fn prepare_dashboard(&mut self) {
        resize(&mut self.0, 1320.);
        resize(&mut self.0, 640.);
        enable_editing(&mut self.0);
    }

    fn dashboard(&mut self) -> impl Future<Output = Dashboard> {
        let activity = self
            .0
            .named_bounds("grid-layout-activity")
            .expect("Draw Activity");
        let status = self
            .0
            .named_bounds("grid-layout-status")
            .expect("Draw Status");
        let cards = if activity.top() == status.top() && activity.right() <= status.left() {
            CardArrangement::ActivityBeforeStatusInOneRow
        } else if activity.top() == status.top() && status.right() <= activity.left() {
            CardArrangement::StatusBeforeActivityInOneRow
        } else if activity.left() == status.left() && status.bottom() <= activity.top() {
            CardArrangement::StatusAboveActivityInOneColumn
        } else {
            CardArrangement::Other
        };

        ready(Dashboard {
            result: self.0.named_text("grid-layout-result"),
            cards,
        })
    }

    async fn drag_activity(&mut self, cell: DropCell) -> Dashboard {
        match cell {
            DropCell::Occupied => drag_to_occupied_cell(&mut self.0),
            DropCell::Available => drag_to_available_cell(&mut self.0),
        }
        self.dashboard().await
    }

    fn focus_column_control(&mut self) -> impl Future<Output = bool> {
        ready(self.0.focus_named("grid-layout-columns"))
    }

    async fn press_enter(&mut self) -> Dashboard {
        self.0.press_key("enter");
        self.0.redraw();
        self.dashboard().await
    }
}
