//! Define the 19 `GridLayout` acceptance scenarios shared across desktop modes.

use super::{
    dsl::GridLayoutSteps,
    protocol::{GridLayoutPanel, Input},
};

pub(super) struct GridLayoutSpec<'a, P> {
    panel: &'a mut P,
}

fn near(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() <= 2.0
}

impl<'a, P: GridLayoutPanel> GridLayoutSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open_grid_layout(&mut self) {
        let mut s = GridLayoutSteps::new(self.panel);
        s.open().await;
        for (id, title, value, detail) in [
            ("revenue", "Revenue", "$48,210", "Up 12% from last week"),
            ("orders", "Orders", "1,284", "312 awaiting shipment"),
            ("visitors", "Visitors", "23,906", "Peak at 14:00"),
            ("conversion", "Conversion", "5.4%", "Target 6%"),
            ("refunds", "Refunds", "18", "Two need review"),
            ("inventory", "Inventory", "92%", "Three products low"),
            (
                "notes",
                "Notes",
                "Pinned",
                "Locked in place: other tiles flow around it",
            ),
        ] {
            s.expect_text(&format!("grid-dash-tile-{id}-title"), title)
                .await;
            s.expect_text(&format!("grid-dash-tile-{id}-value"), value)
                .await;
            s.expect_text(&format!("grid-dash-tile-{id}-detail"), detail)
                .await;
            let has_resize = s.has_node(&format!("grid-dash-tile-{id}-resize")).await;
            assert_eq!(has_resize, id != "notes", "Resize handle on {id}");
        }
        for id in ["revenue", "orders", "visitors", "conversion"] {
            assert!(s.has_node(&format!("grid-handle-tile-{id}")).await);
            assert!(s.has_node(&format!("grid-handle-tile-{id}-resize")).await);
        }
        s.expect_text(
            "grid-dash-report",
            "Rearrange a tile to see the saved layout.",
        )
        .await;
    }

    pub(super) async fn drag_orders_to_empty_position(&mut self) {
        let mut s = GridLayoutSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("grid-layout-mode-free")).await);
        assert!(
            s.act(Input::DragTile {
                canvas: "grid-dash-canvas",
                cols: 12,
                tile: "grid-dash-tile-orders",
                dx_cols: 0.0,
                dy_rows: 7.0,
            })
            .await
        );
        s.expect_report_contains("orders (6, 7) 3×2").await;
    }

    pub(super) async fn resize_revenue(&mut self) {
        let mut s = GridLayoutSteps::new(self.panel);
        s.open().await;
        assert!(
            s.act(Input::DragResize {
                canvas: "grid-dash-canvas",
                cols: 12,
                tile_resize: "grid-dash-tile-revenue-resize",
                dx_cols: -1.0,
                dy_rows: 0.0,
            })
            .await
        );
        s.expect_report_contains("revenue (0, 0) 5×4").await;
        s.expect_text("grid-dash-tile-revenue-value", "$48,210")
            .await;
    }

    pub(super) async fn try_to_drag_notes(&mut self) {
        let mut s = GridLayoutSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("grid-layout-mode-free")).await);
        let before = s.bounds("grid-dash-tile-notes").await;
        assert!(
            s.act(Input::DragTile {
                canvas: "grid-dash-canvas",
                cols: 12,
                tile: "grid-dash-tile-notes",
                dx_cols: 0.0,
                dy_rows: 3.0,
            })
            .await
        );
        let after = s.bounds("grid-dash-tile-notes").await;
        assert!(near(before.left, after.left) && near(before.top, after.top));
        assert!(!s.has_node("grid-dash-tile-notes-resize").await);
        s.expect_text("grid-dash-tile-notes-value", "Pinned").await;
        s.expect_text("grid-dash-report", "Selected: notes").await;
    }

    pub(super) async fn drop_tile_onto_occupied_space(&mut self) {
        let mut s = GridLayoutSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("grid-layout-mode-free")).await);
        assert!(s.act(Input::Enter("grid-dash-prevent-collision")).await);
        let orders_before = s.bounds("grid-dash-tile-orders").await;
        let visitors_before = s.bounds("grid-dash-tile-visitors").await;
        assert!(
            s.act(Input::DragTile {
                canvas: "grid-dash-canvas",
                cols: 12,
                tile: "grid-dash-tile-orders",
                dx_cols: 3.0,
                dy_rows: 0.0,
            })
            .await
        );
        let orders_after = s.bounds("grid-dash-tile-orders").await;
        let visitors_after = s.bounds("grid-dash-tile-visitors").await;
        assert!(near(orders_before.left, orders_after.left));
        assert!(near(visitors_before.left, visitors_after.left));
        s.expect_text("grid-dash-report", "Selected: orders").await;
    }

    pub(super) async fn enable_one_column(&mut self) {
        let mut s = GridLayoutSteps::new(self.panel);
        s.open().await;
        let visitors_before = s.bounds("grid-dash-tile-visitors").await;
        assert!(s.act(Input::Enter("grid-dash-one-column")).await);
        let rev = s.bounds("grid-dash-tile-revenue").await;
        let ord = s.bounds("grid-dash-tile-orders").await;
        assert!(near(rev.left, ord.left));
        assert!(ord.top > rev.top);
        assert!(!s.has_node("grid-dash-tile-revenue-resize").await);
        assert!(
            s.act(Input::DragTile {
                canvas: "grid-dash-canvas",
                cols: 1,
                tile: "grid-dash-tile-orders",
                dx_cols: 0.0,
                dy_rows: 2.0,
            })
            .await
        );
        assert!(s.act(Input::Enter("grid-dash-one-column")).await);
        let visitors_after = s.bounds("grid-dash-tile-visitors").await;
        assert!(near(visitors_before.left, visitors_after.left));
        assert!(near(visitors_before.top, visitors_after.top));
    }

    pub(super) async fn try_to_resize_inventory(&mut self) {
        let mut s = GridLayoutSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("grid-layout-mode-free")).await);
        assert!(s.act(Input::Enter("grid-dash-editable")).await);
        assert!(!s.has_node("grid-dash-tile-inventory-resize").await);
        assert!(s.has_node("grid-handle-tile-revenue-resize").await);
        let inv_before = s.bounds("grid-dash-tile-inventory").await;
        assert!(
            s.act(Input::DragTile {
                canvas: "grid-dash-canvas",
                cols: 12,
                tile: "grid-dash-tile-orders",
                dx_cols: 0.0,
                dy_rows: 7.0,
            })
            .await
        );
        let inv_after = s.bounds("grid-dash-tile-inventory").await;
        assert!(near(inv_before.left, inv_after.left));
        assert!(near(inv_before.width, inv_after.width));
    }

    pub(super) async fn choose_reset_layout(&mut self) {
        let mut s = GridLayoutSteps::new(self.panel);
        s.open().await;
        let rev_orig = s.bounds("grid-dash-tile-revenue").await;
        let ord_orig = s.bounds("grid-dash-tile-orders").await;
        assert!(s.act(Input::Enter("grid-layout-mode-free")).await);
        assert!(
            s.act(Input::DragResize {
                canvas: "grid-dash-canvas",
                cols: 12,
                tile_resize: "grid-dash-tile-revenue-resize",
                dx_cols: -1.0,
                dy_rows: 0.0,
            })
            .await
        );
        assert!(
            s.act(Input::DragTile {
                canvas: "grid-dash-canvas",
                cols: 12,
                tile: "grid-dash-tile-orders",
                dx_cols: 0.0,
                dy_rows: 7.0,
            })
            .await
        );
        assert!(s.act(Input::Enter("grid-layout-reset-layout")).await);
        let rev_reset = s.bounds("grid-dash-tile-revenue").await;
        let ord_reset = s.bounds("grid-dash-tile-orders").await;
        assert!(near(rev_orig.width, rev_reset.width));
        assert!(near(ord_orig.top, ord_reset.top));
        assert_eq!(s.checked("grid-layout-mode-free").await, Some(true));
        s.expect_text("grid-dash-report", "Selected: orders").await;
    }

    pub(super) async fn compare_visible_headings_and_descriptions(&mut self) {
        let mut s = GridLayoutSteps::new(self.panel);
        s.open().await;
        s.expect_text("panel-title", "GridLayout").await;
        s.expect_text(
            "panel-description",
            "A grid whose items can be dragged and resized into place.",
        )
        .await;
        s.expect_text("grid-dash-heading", "Dashboard").await;
        s.expect_text(
            "grid-dash-description",
            "Drag a tile to move it and drag its corner to resize it. Click a tile, then use the arrow keys to move it and Shift with the arrow keys to resize it.",
        )
        .await;
        s.expect_text("grid-handle-heading", "Drag Handle").await;
        s.expect_text(
            "grid-handle-description",
            "Tiles move only by their header, leaving the body free for its own pointer interaction.",
        )
        .await;
    }

    pub(super) async fn read_layout_positions_from_zero(&mut self) {
        let mut s = GridLayoutSteps::new(self.panel);
        s.open().await;
        assert_eq!(s.checked("grid-layout-mode-vertical").await, Some(true));
        assert_eq!(s.checked("grid-layout-mode-horizontal").await, Some(false));
        assert_eq!(s.checked("grid-layout-mode-free").await, Some(false));
        assert_eq!(s.checked("grid-dash-prevent-collision").await, Some(false));
        assert_eq!(s.checked("grid-dash-one-column").await, Some(false));
        assert_eq!(s.checked("grid-dash-editable").await, Some(true));
        let rev = s.bounds("grid-dash-tile-revenue").await;
        let ord = s.bounds("grid-dash-tile-orders").await;
        let vis = s.bounds("grid-dash-tile-visitors").await;
        let conv = s.bounds("grid-dash-tile-conversion").await;
        let ref_tile = s.bounds("grid-dash-tile-refunds").await;
        let inv = s.bounds("grid-dash-tile-inventory").await;
        let notes = s.bounds("grid-dash-tile-notes").await;
        assert!(rev.left < ord.left && ord.left < vis.left);
        assert!(near(ord.left, conv.left) && conv.top > ord.top);
        assert!(ref_tile.top > rev.top && near(ref_tile.top, inv.top) && near(inv.top, notes.top));
    }

    pub(super) async fn shrink_revenue_beyond_minimum(&mut self) {
        let mut s = GridLayoutSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("grid-layout-mode-free")).await);
        assert!(
            s.act(Input::DragResize {
                canvas: "grid-dash-canvas",
                cols: 12,
                tile_resize: "grid-dash-tile-revenue-resize",
                dx_cols: -3.0,
                dy_rows: -2.0,
            })
            .await
        );
        s.expect_report_contains("revenue (0, 0) 3×2").await;
        assert!(
            s.act(Input::DragResize {
                canvas: "grid-dash-canvas",
                cols: 12,
                tile_resize: "grid-dash-tile-revenue-resize",
                dx_cols: -2.0,
                dy_rows: -1.0,
            })
            .await
        );
        s.expect_report_contains("revenue (0, 0) 3×2").await;
    }

    pub(super) async fn enlarge_conversion_beyond_maximum(&mut self) {
        let mut s = GridLayoutSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("grid-layout-mode-free")).await);
        assert!(
            s.act(Input::DragTile {
                canvas: "grid-dash-canvas",
                cols: 12,
                tile: "grid-dash-tile-conversion",
                dx_cols: -6.0,
                dy_rows: 5.0,
            })
            .await
        );
        assert!(
            s.act(Input::DragResize {
                canvas: "grid-dash-canvas",
                cols: 12,
                tile_resize: "grid-dash-tile-conversion-resize",
                dx_cols: 2.0,
                dy_rows: 2.0,
            })
            .await
        );
        s.expect_report_contains("conversion (0, 7) 8×4").await;
        assert!(
            s.act(Input::DragResize {
                canvas: "grid-dash-canvas",
                cols: 12,
                tile_resize: "grid-dash-tile-conversion-resize",
                dx_cols: 2.0,
                dy_rows: 2.0,
            })
            .await
        );
        s.expect_report_contains("conversion (0, 7) 8×4").await;
    }

    pub(super) async fn select_free(&mut self) {
        let mut s = GridLayoutSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("grid-layout-mode-free")).await);
        assert_eq!(s.checked("grid-layout-mode-free").await, Some(true));
        assert_eq!(s.checked("grid-layout-mode-vertical").await, Some(false));
    }

    pub(super) async fn select_horizontal(&mut self) {
        let mut s = GridLayoutSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("grid-layout-mode-free")).await);
        assert!(s.act(Input::Enter("grid-layout-mode-horizontal")).await);
        assert_eq!(s.checked("grid-layout-mode-horizontal").await, Some(true));
        assert_eq!(s.checked("grid-layout-mode-free").await, Some(false));
    }

    pub(super) async fn press_right_arrow_on_orders(&mut self) {
        let mut s = GridLayoutSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("grid-layout-mode-free")).await);
        assert!(
            s.act(Input::DragResize {
                canvas: "grid-dash-canvas",
                cols: 12,
                tile_resize: "grid-dash-tile-visitors-resize",
                dx_cols: -1.0,
                dy_rows: 0.0,
            })
            .await
        );
        assert!(
            s.act(Input::DragTile {
                canvas: "grid-dash-canvas",
                cols: 12,
                tile: "grid-dash-tile-visitors",
                dx_cols: 1.0,
                dy_rows: 0.0,
            })
            .await
        );
        // Click Orders to select and focus it, then press Right Arrow.
        assert!(
            s.act(Input::DragTile {
                canvas: "grid-dash-canvas",
                cols: 12,
                tile: "grid-dash-tile-orders",
                dx_cols: 0.0,
                dy_rows: 0.0,
            })
            .await
        );
        assert!(s.act(Input::PressKey("right")).await);
        s.expect_report_contains("orders (7, 0) 3×2").await;
    }

    pub(super) async fn press_shift_right_arrow_on_orders(&mut self) {
        let mut s = GridLayoutSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("grid-layout-mode-free")).await);
        assert!(
            s.act(Input::DragResize {
                canvas: "grid-dash-canvas",
                cols: 12,
                tile_resize: "grid-dash-tile-visitors-resize",
                dx_cols: -1.0,
                dy_rows: 0.0,
            })
            .await
        );
        assert!(
            s.act(Input::DragTile {
                canvas: "grid-dash-canvas",
                cols: 12,
                tile: "grid-dash-tile-visitors",
                dx_cols: 1.0,
                dy_rows: 0.0,
            })
            .await
        );
        assert!(
            s.act(Input::DragTile {
                canvas: "grid-dash-canvas",
                cols: 12,
                tile: "grid-dash-tile-orders",
                dx_cols: 0.0,
                dy_rows: 0.0,
            })
            .await
        );
        assert!(s.act(Input::PressShiftKey("right")).await);
        s.expect_report_contains("orders (6, 0) 4×2").await;
    }

    pub(super) async fn drag_tile_by_body(&mut self) {
        let mut s = GridLayoutSteps::new(self.panel);
        s.open().await;
        let before = s.bounds("grid-handle-tile-orders").await;
        assert!(
            s.act(Input::DragTile {
                canvas: "grid-handle-canvas",
                cols: 6,
                tile: "grid-handle-tile-orders-body",
                dx_cols: 0.0,
                dy_rows: 5.0,
            })
            .await
        );
        let after = s.bounds("grid-handle-tile-orders").await;
        assert!(near(before.left, after.left) && near(before.top, after.top));
    }

    pub(super) async fn drag_header_into_empty_position(&mut self) {
        let mut s = GridLayoutSteps::new(self.panel);
        s.open().await;
        let dash_before = s.bounds("grid-dash-tile-orders").await;
        let orders_before = s.bounds("grid-handle-tile-orders").await;
        assert!(
            s.act(Input::DragTile {
                canvas: "grid-handle-canvas",
                cols: 6,
                tile: "grid-handle-tile-orders-header",
                dx_cols: 0.0,
                dy_rows: 5.0,
            })
            .await
        );
        let orders_after = s.bounds("grid-handle-tile-orders").await;
        let dash_after = s.bounds("grid-dash-tile-orders").await;
        assert!(orders_after.top > orders_before.top + 100.0);
        assert!(near(dash_before.top, dash_after.top));
        s.expect_text(
            "grid-dash-report",
            "Rearrange a tile to see the saved layout.",
        )
        .await;
    }

    pub(super) async fn select_orders_before_moving(&mut self) {
        let mut s = GridLayoutSteps::new(self.panel);
        s.open().await;
        assert!(
            s.act(Input::DragTile {
                canvas: "grid-dash-canvas",
                cols: 12,
                tile: "grid-dash-tile-orders",
                dx_cols: 0.0,
                dy_rows: 0.0,
            })
            .await
        );
        s.expect_text("grid-dash-report", "Selected: orders").await;
    }
}
