//! Verify all `VirtualList` acceptance scenarios against the Kit specification.

use super::{dsl::VirtualListSteps, protocol::VirtualListPanel};

pub(super) struct VirtualListSpec<'a, P> {
    steps: VirtualListSteps<'a, P>,
}

impl<'a, P: VirtualListPanel> VirtualListSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self {
            steps: VirtualListSteps::new(panel),
        }
    }

    pub(super) async fn open_virtual_list(&mut self) {
        self.steps.open_before_layout().await;
        self.steps
            .expect_text("virtual-list-visible-range", "Visible: 0..0")
            .await;

        self.steps.settle().await;
        self.steps
            .expect_text("virtual-list-visible-range", "Visible: 0..34")
            .await;
        self.steps
            .expect_text("virtual-list-dataset", "Dataset: Standard")
            .await;
        self.steps
            .expect_text("virtual-list-axis", "Axis: Both")
            .await;
        self.steps.expect_text("virtual-list-top", "Top").await;
        self.steps
            .expect_text("virtual-list-jump-50", "Row 50")
            .await;
        self.steps
            .expect_text("virtual-list-center-25", "Center 25")
            .await;
        self.steps
            .expect_text("virtual-list-bottom", "Bottom")
            .await;

        let dataset = self.steps.bounds("virtual-list-dataset").await;
        let axis = self.steps.bounds("virtual-list-axis").await;
        let top = self.steps.bounds("virtual-list-top").await;
        let r50 = self.steps.bounds("virtual-list-jump-50").await;
        let c25 = self.steps.bounds("virtual-list-center-25").await;
        let bottom = self.steps.bounds("virtual-list-bottom").await;
        assert!(dataset.right() <= axis.left + 1.0);
        assert!(axis.right() <= top.left + 1.0);
        assert!(top.right() <= r50.left + 1.0);
        assert!(r50.right() <= c25.left + 1.0);
        assert!(c25.right() <= bottom.left + 1.0);

        self.steps
            .expect_text("virtual-list-row-0-0", "row: 0")
            .await;
        self.steps.expect_text("virtual-list-row-0-1", "1").await;
        self.steps.expect_text("virtual-list-row-0-2", "2").await;
        self.steps.expect_text("virtual-list-row-0-3", "3").await;
        self.steps
            .expect_text("virtual-list-row-1-0", "row: 1")
            .await;
        self.steps.expect_text("virtual-list-row-1-1", "1").await;
    }

    pub(super) async fn choose_row_50(&mut self) {
        self.steps.open().await;
        self.steps.click("virtual-list-bottom").await;
        self.steps.click("virtual-list-jump-50").await;
        let viewport = self.steps.bounds("virtual-list-rows").await;
        let row50 = self.steps.bounds("virtual-list-row-50").await;
        let row51 = self.steps.bounds("virtual-list-row-51").await;
        assert!(row50.top >= viewport.top - 2.0 && row50.top <= viewport.top + 36.0);
        assert!(row51.top > row50.top);
        let range = self.steps.text("virtual-list-visible-range").await;
        assert!(range.starts_with("Visible: "), "{range}");
        let (start, end) = parse_range(&range);
        assert!(
            start <= 50 && 50 < end,
            "Range `{range}` should cover row 50"
        );
    }

    pub(super) async fn choose_center_25(&mut self) {
        self.steps.open().await;
        self.steps.click("virtual-list-jump-50").await;
        self.steps.click("virtual-list-center-25").await;
        let viewport = self.steps.bounds("virtual-list-rows").await;
        let row24 = self.steps.bounds("virtual-list-row-24").await;
        let row25 = self.steps.bounds("virtual-list-row-25").await;
        let row26 = self.steps.bounds("virtual-list-row-26").await;
        assert!(row24.top < row25.top && row25.top < row26.top);
        assert!(
            (row25.center_y() - viewport.center_y()).abs() <= 20.0,
            "Row 25 should center vertically"
        );
    }

    pub(super) async fn choose_bottom(&mut self) {
        self.steps.open().await;
        self.steps.click("virtual-list-jump-50").await;
        self.steps.click("virtual-list-bottom").await;
        self.steps
            .expect_text("virtual-list-row-4999-0", "row: 4999")
            .await;
        assert!(!self.steps.has_node("virtual-list-row-5000").await);
        self.steps
            .expect_text("virtual-list-visible-range", "Visible: 4967..5000")
            .await;
    }

    pub(super) async fn choose_top(&mut self) {
        self.steps.open().await;
        self.steps.click("virtual-list-bottom").await;
        self.steps
            .expect_text("virtual-list-row-4999-0", "row: 4999")
            .await;
        self.steps.click("virtual-list-top").await;
        self.steps
            .expect_text("virtual-list-row-0-0", "row: 0")
            .await;
        self.steps
            .expect_text("virtual-list-visible-range", "Visible: 0..34")
            .await;
    }

    pub(super) async fn scroll_wide_bottom_right(&mut self) {
        self.steps.open().await;
        self.steps.click("virtual-list-dataset").await;
        self.steps.click("virtual-list-dataset-wide").await;
        self.steps
            .expect_text("virtual-list-dataset", "Dataset: Wide")
            .await;
        self.steps.click("virtual-list-bottom").await;
        self.steps.scroll_right_end("virtual-list-rows").await;
        self.steps
            .expect_text("virtual-list-row-99-0", "row: 99")
            .await;
        self.steps.expect_text("virtual-list-row-99-99", "99").await;
        assert!(!self.steps.has_node("virtual-list-row-100").await);
        assert!(!self.steps.has_node("virtual-list-row-99-100").await);
    }

    pub(super) async fn choose_bottom_in_stress(&mut self) {
        self.steps.open().await;
        self.steps.click("virtual-list-dataset").await;
        self.steps.click("virtual-list-dataset-stress").await;
        self.steps.click("virtual-list-bottom").await;
        self.steps
            .expect_text("virtual-list-row-499998-0", "row: 499998")
            .await;
        self.steps
            .expect_text("virtual-list-row-499999-0", "row: 499999")
            .await;
        assert!(!self.steps.has_node("virtual-list-row-500000").await);
    }

    pub(super) async fn read_short_grid(&mut self) {
        self.steps.open().await;
        self.steps.click("virtual-list-dataset").await;
        self.steps.click("virtual-list-dataset-short").await;
        for row in 0..5 {
            self.steps
                .expect_text(&format!("virtual-list-row-{row}-0"), &format!("row: {row}"))
                .await;
        }
        assert!(!self.steps.has_node("virtual-list-row-5").await);
        let y_before = self.steps.vertical_offset("virtual-list-rows").await;
        self.steps.scroll_bottom_end("virtual-list-rows").await;
        let y_after = self.steps.vertical_offset("virtual-list-rows").await;
        assert!((y_after - y_before).abs() <= 0.5);

        let x_before = self.steps.bounds("virtual-list-row-0-0").await.left;
        self.steps.scroll_right_end("virtual-list-rows").await;
        let x_after = self.steps.bounds("virtual-list-row-0-0").await.left;
        assert!(x_after < x_before);
        self.steps.expect_text("virtual-list-row-0-9", "9").await;
        assert!(!self.steps.has_node("virtual-list-row-0-10").await);
    }

    pub(super) async fn choose_vertical_axis(&mut self) {
        self.steps.open().await;
        self.steps.click("virtual-list-axis").await;
        assert_eq!(
            self.steps.checked("virtual-list-axis-both").await,
            Some(true)
        );
        assert_eq!(
            self.steps.checked("virtual-list-axis-vertical").await,
            Some(false)
        );
        self.steps.click("virtual-list-axis-vertical").await;
        self.steps
            .expect_text("virtual-list-axis", "Axis: Vertical")
            .await;
        let y_before = self.steps.vertical_offset("virtual-list-rows").await;
        let x_before = self.steps.bounds("virtual-list-row-0-0").await.left;
        self.steps.wheel("virtual-list-rows", -200.0, -200.0).await;
        let y_after = self.steps.vertical_offset("virtual-list-rows").await;
        let x_after = self.steps.bounds("virtual-list-row-0-0").await.left;
        assert!(y_after < y_before);
        assert!((x_after - x_before).abs() <= 0.5);
    }

    pub(super) async fn choose_horizontal_axis(&mut self) {
        self.steps.open().await;
        self.steps.click("virtual-list-dataset").await;
        self.steps.click("virtual-list-dataset-wide").await;
        self.steps.click("virtual-list-axis").await;
        self.steps.click("virtual-list-axis-horizontal").await;
        self.steps
            .expect_text("virtual-list-axis", "Axis: Horizontal")
            .await;
        let y_before = self.steps.vertical_offset("virtual-list-rows").await;
        let x_before = self.steps.bounds("virtual-list-row-0-0").await.left;
        self.steps.wheel("virtual-list-rows", -200.0, -200.0).await;
        let y_after = self.steps.vertical_offset("virtual-list-rows").await;
        let x_after = self.steps.bounds("virtual-list-row-0-0").await.left;
        assert!((y_after - y_before).abs() <= 0.5);
        assert!(x_after < x_before);
    }

    pub(super) async fn choose_both_axis(&mut self) {
        self.steps.open().await;
        self.steps.click("virtual-list-dataset").await;
        self.steps.click("virtual-list-dataset-wide").await;
        self.steps.click("virtual-list-axis").await;
        self.steps.click("virtual-list-axis-horizontal").await;
        self.steps.click("virtual-list-axis").await;
        self.steps.click("virtual-list-axis-both").await;
        self.steps
            .expect_text("virtual-list-axis", "Axis: Both")
            .await;
        let y_before = self.steps.vertical_offset("virtual-list-rows").await;
        let x_before = self.steps.bounds("virtual-list-row-0-0").await.left;
        self.steps.wheel("virtual-list-rows", -180.0, -180.0).await;
        let y_after = self.steps.vertical_offset("virtual-list-rows").await;
        let x_after = self.steps.bounds("virtual-list-row-0-0").await.left;
        assert!(y_after < y_before);
        assert!(x_after < x_before);
    }

    pub(super) async fn headings(&mut self) {
        self.steps.open().await;
        self.steps.expect_text("panel-title", "VirtualList").await;
        self.steps
            .expect_text(
                "panel-description",
                "Add vertical or horizontal, or both scrollbars to a container, and use `virtual_list` to render a large number of items.",
            )
            .await;
    }

    pub(super) async fn scroll_across_first_row(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_text("virtual-list-row-0-0", "row: 0")
            .await;
        self.steps.scroll_right_end("virtual-list-rows").await;
        self.steps.expect_text("virtual-list-row-0-99", "99").await;
        assert!(!self.steps.has_node("virtual-list-row-0-100").await);
    }

    pub(super) async fn return_to_standard(&mut self) {
        self.steps.open().await;
        self.steps.click("virtual-list-dataset").await;
        self.steps.click("virtual-list-dataset-wide").await;
        self.steps.click("virtual-list-dataset").await;
        assert_eq!(
            self.steps.checked("virtual-list-dataset-wide").await,
            Some(true)
        );
        self.steps.click("virtual-list-dataset-standard").await;
        self.steps
            .expect_text("virtual-list-dataset", "Dataset: Standard")
            .await;
        self.steps.scroll_right_end("virtual-list-rows").await;
        self.steps.expect_text("virtual-list-row-0-29", "29").await;
        assert!(!self.steps.has_node("virtual-list-row-0-30").await);
        self.steps.click("virtual-list-bottom").await;
        self.steps
            .expect_text("virtual-list-row-4999-0", "row: 4999")
            .await;
    }

    pub(super) async fn scroll_across_last_row(&mut self) {
        self.steps.open().await;
        self.steps.click("virtual-list-dataset").await;
        self.steps.click("virtual-list-dataset-stress").await;
        self.steps.click("virtual-list-bottom").await;
        self.steps.scroll_right_end("virtual-list-rows").await;
        self.steps
            .expect_text("virtual-list-row-499999-0", "row: 499999")
            .await;
        self.steps
            .expect_text("virtual-list-row-499999-99", "99")
            .await;
        assert!(!self.steps.has_node("virtual-list-row-499999-100").await);
    }

    pub(super) async fn measure_data_cells(&mut self) {
        self.steps.open().await;
        let c0 = self.steps.bounds("virtual-list-row-0-0").await;
        let c1 = self.steps.bounds("virtual-list-row-0-1").await;
        let r1 = self.steps.bounds("virtual-list-row-1-0").await;
        assert!((c0.width - 100.0).abs() <= 1.0);
        assert!((c0.height - 30.0).abs() <= 1.0);
        assert!((c1.width - 100.0).abs() <= 1.0);
        assert!((c1.height - 30.0).abs() <= 1.0);
        assert!((c1.left - c0.right() - 4.0).abs() <= 1.0);
        assert!((r1.top - c0.bottom() - 4.0).abs() <= 1.0);
    }

    pub(super) async fn visible_range_format(&mut self) {
        self.steps.open().await;
        self.steps.click("virtual-list-bottom").await;
        let range = self.steps.text("virtual-list-visible-range").await;
        assert_eq!(range, "Visible: 4967..5000");
        assert!(self.steps.has_node("virtual-list-row-4999").await);
        assert!(!self.steps.has_node("virtual-list-row-5000").await);
    }
}

fn parse_range(label: &str) -> (usize, usize) {
    let body = label
        .strip_prefix("Visible: ")
        .expect("Visible range prefix");
    let (a, b) = body.split_once("..").expect("Range separator");
    (a.parse().unwrap(), b.parse().unwrap())
}
