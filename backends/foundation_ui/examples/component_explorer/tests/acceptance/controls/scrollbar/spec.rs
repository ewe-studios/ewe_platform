//! Verify all `Scrollbar` acceptance scenarios against the Kit specification.

use super::{
    dsl::ScrollbarSteps,
    protocol::{Axis, ScrollbarPanel},
};

pub(super) struct ScrollbarSpec<'a, P> {
    steps: ScrollbarSteps<'a, P>,
}

impl<'a, P: ScrollbarPanel> ScrollbarSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self {
            steps: ScrollbarSteps::new(panel),
        }
    }

    pub(super) async fn open_scrollbar(&mut self) {
        self.steps.open().await;
        self.steps.expect_text("scrollbar-options", "Options").await;
        let opts = self.steps.bounds("scrollbar-options").await;
        let frame = self.steps.bounds("scrollbar-frame").await;
        assert!(opts.bottom() <= frame.top + 1.0);
        assert!((frame.width - 854.0).abs() <= 2.0);
        assert!((frame.height - 1162.0).abs() <= 2.0);
        for index in 0..=23 {
            self.steps
                .expect_text(
                    &format!("scrollbar-row-{index}-label"),
                    &format!("Item {index}"),
                )
                .await;
        }
        assert!(!self.steps.has_node("scrollbar-row-24-label").await);
    }

    pub(super) async fn open_dataset_and_placement_menus(&mut self) {
        self.steps.open().await;
        self.steps.click("scrollbar-options").await;
        let dataset_row = self.steps.bounds("scrollbar-opt-dataset").await;
        let placement_row = self.steps.bounds("scrollbar-opt-placement").await;
        assert!(dataset_row.bottom() <= placement_row.top + 1.0);
        self.steps
            .expect_icon_suffix("scrollbar-opt-dataset-chevron", "chevron-right.svg")
            .await;
        self.steps
            .expect_icon_suffix("scrollbar-opt-placement-chevron", "chevron-right.svg")
            .await;

        self.steps.click("scrollbar-opt-dataset").await;
        assert_eq!(
            self.steps.checked("scrollbar-dataset-standard").await,
            Some(true)
        );
        assert_eq!(
            self.steps.checked("scrollbar-dataset-wide").await,
            Some(false)
        );
        assert_eq!(
            self.steps.checked("scrollbar-dataset-stress").await,
            Some(false)
        );
        assert_eq!(
            self.steps.checked("scrollbar-dataset-short").await,
            Some(false)
        );
        let d0 = self.steps.bounds("scrollbar-dataset-standard").await;
        let d1 = self.steps.bounds("scrollbar-dataset-wide").await;
        let d2 = self.steps.bounds("scrollbar-dataset-stress").await;
        let d3 = self.steps.bounds("scrollbar-dataset-short").await;
        assert!(
            d0.bottom() <= d1.top + 1.0
                && d1.bottom() <= d2.top + 1.0
                && d2.bottom() <= d3.top + 1.0
        );

        self.steps.click("scrollbar-opt-placement").await;
        assert_eq!(
            self.steps.checked("scrollbar-placement-top-left").await,
            Some(false)
        );
        assert_eq!(
            self.steps.checked("scrollbar-placement-top-right").await,
            Some(false)
        );
        assert_eq!(
            self.steps.checked("scrollbar-placement-bottom-left").await,
            Some(false)
        );
        assert_eq!(
            self.steps.checked("scrollbar-placement-bottom-right").await,
            Some(true)
        );
    }

    pub(super) async fn scroll_wide_last_row(&mut self) {
        self.steps.open().await;
        self.steps.click("scrollbar-options").await;
        self.steps.click("scrollbar-opt-dataset").await;
        self.steps.click("scrollbar-dataset-wide").await;
        self.steps.scroll_bottom("scrollbar-rows").await;
        self.steps
            .expect_text("scrollbar-row-99-label", "Item 99")
            .await;
        assert!(!self.steps.has_node("scrollbar-row-100").await);
    }

    pub(super) async fn scroll_stress_bottom(&mut self) {
        self.steps.open().await;
        self.steps.click("scrollbar-options").await;
        self.steps.click("scrollbar-opt-dataset").await;
        self.steps.click("scrollbar-dataset-stress").await;
        self.steps.scroll_bottom("scrollbar-rows").await;
        self.steps
            .expect_text("scrollbar-row-499999-label", "Item 499999")
            .await;
        assert!(!self.steps.has_node("scrollbar-row-500000").await);
    }

    pub(super) async fn scroll_standard_bottom(&mut self) {
        self.steps.open().await;
        self.steps.scroll_bottom("scrollbar-rows").await;
        self.steps
            .expect_text("scrollbar-row-4999-label", "Item 4999")
            .await;
        assert!(!self.steps.has_node("scrollbar-row-5000").await);
    }

    pub(super) async fn select_short(&mut self) {
        self.steps.open().await;
        self.steps.click("scrollbar-options").await;
        self.steps.click("scrollbar-opt-dataset").await;
        self.steps.click("scrollbar-dataset-short").await;
        for index in 0..5 {
            self.steps
                .expect_text(
                    &format!("scrollbar-row-{index}-label"),
                    &format!("Item {index}"),
                )
                .await;
        }
        assert!(!self.steps.has_node("scrollbar-row-5").await);

        let y_before = self.steps.vertical_offset("scrollbar-rows").await;
        self.steps.scroll_bottom("scrollbar-rows").await;
        let y_after = self.steps.vertical_offset("scrollbar-rows").await;
        assert!((y_after - y_before).abs() <= 0.5);

        let x_before = self.steps.row_left("scrollbar-row-0").await.unwrap();
        self.steps.wheel("scrollbar-rows", -240.0, 0.0).await;
        let x_after = self.steps.row_left("scrollbar-row-0").await.unwrap();
        assert!(x_after < x_before);
    }

    pub(super) async fn change_placement_top_left(&mut self) {
        self.steps.open().await;
        self.steps.click("scrollbar-options").await;
        self.steps.click("scrollbar-opt-dataset").await;
        self.steps.click("scrollbar-dataset-wide").await;
        self.steps.click("scrollbar-options").await;
        self.steps.click("scrollbar-opt-placement").await;
        self.steps.click("scrollbar-placement-top-left").await;
        self.steps.hover("scrollbar-rows").await;

        let vp = self.steps.bounds("scrollbar-rows").await;
        let v = self
            .steps
            .track_edge("scrollbar-rows", Axis::Vertical)
            .await
            .expect("Vertical track");
        let h = self
            .steps
            .track_edge("scrollbar-rows", Axis::Horizontal)
            .await
            .expect("Horizontal track");
        assert!((v.left - vp.left).abs() <= 24.0);
        assert!((h.top - vp.top).abs() <= 24.0);
    }

    pub(super) async fn change_placement_top_right(&mut self) {
        self.steps.open().await;
        self.steps.click("scrollbar-options").await;
        self.steps.click("scrollbar-opt-placement").await;
        self.steps.click("scrollbar-placement-top-left").await;
        self.steps.click("scrollbar-options").await;
        self.steps.click("scrollbar-opt-placement").await;
        self.steps.click("scrollbar-placement-top-right").await;
        self.steps.hover("scrollbar-rows").await;

        let vp = self.steps.bounds("scrollbar-rows").await;
        let v = self
            .steps
            .track_edge("scrollbar-rows", Axis::Vertical)
            .await
            .expect("Vertical track");
        let h = self
            .steps
            .track_edge("scrollbar-rows", Axis::Horizontal)
            .await
            .expect("Horizontal track");
        assert!((v.right() - vp.right()).abs() <= 24.0);
        assert!((h.top - vp.top).abs() <= 24.0);
    }

    pub(super) async fn change_placement_bottom_left(&mut self) {
        self.steps.open().await;
        self.steps.click("scrollbar-options").await;
        self.steps.click("scrollbar-opt-placement").await;
        self.steps.click("scrollbar-placement-top-right").await;
        self.steps.click("scrollbar-options").await;
        self.steps.click("scrollbar-opt-placement").await;
        self.steps.click("scrollbar-placement-bottom-left").await;
        self.steps.hover("scrollbar-rows").await;

        let vp = self.steps.bounds("scrollbar-rows").await;
        let v = self
            .steps
            .track_edge("scrollbar-rows", Axis::Vertical)
            .await
            .expect("Vertical track");
        let h = self
            .steps
            .track_edge("scrollbar-rows", Axis::Horizontal)
            .await
            .expect("Horizontal track");
        assert!((v.left - vp.left).abs() <= 24.0);
        assert!((h.bottom() - vp.bottom()).abs() <= 24.0);
    }

    pub(super) async fn change_placement_bottom_right(&mut self) {
        self.steps.open().await;
        self.steps.click("scrollbar-options").await;
        self.steps.click("scrollbar-opt-dataset").await;
        self.steps.click("scrollbar-dataset-wide").await;
        self.steps.click("scrollbar-options").await;
        self.steps.click("scrollbar-opt-placement").await;
        self.steps.click("scrollbar-placement-bottom-left").await;
        self.steps.click("scrollbar-options").await;
        self.steps.click("scrollbar-opt-placement").await;
        self.steps.click("scrollbar-placement-bottom-right").await;
        self.steps.hover("scrollbar-rows").await;

        let vp = self.steps.bounds("scrollbar-rows").await;
        let v = self
            .steps
            .track_edge("scrollbar-rows", Axis::Vertical)
            .await
            .expect("Vertical track");
        let h = self
            .steps
            .track_edge("scrollbar-rows", Axis::Horizontal)
            .await
            .expect("Horizontal track");
        assert!((v.right() - vp.right()).abs() <= 24.0);
        assert!((h.bottom() - vp.bottom()).abs() <= 24.0);
        self.steps.scroll_bottom("scrollbar-rows").await;
        self.steps
            .expect_text("scrollbar-row-99-label", "Item 99")
            .await;
    }

    pub(super) async fn headings_and_thumb_axis_isolation(&mut self) {
        self.steps.open().await;
        self.steps.expect_text("panel-title", "Scrollbar").await;
        self.steps
            .expect_text(
                "panel-description",
                "Add scrollbar to a scrollable element.",
            )
            .await;

        self.steps.click("scrollbar-options").await;
        self.steps.click("scrollbar-opt-dataset").await;
        self.steps.click("scrollbar-dataset-wide").await;
        self.steps.wheel("scrollbar-rows", -200.0, 0.0).await;
        let x_scrolled = self.steps.row_left("scrollbar-row-15").await.unwrap();
        let y_before = self.steps.vertical_offset("scrollbar-rows").await;
        self.steps
            .drag_thumb("scrollbar-rows", Axis::Vertical, 120.0)
            .await;
        let y_after = self.steps.vertical_offset("scrollbar-rows").await;
        let x_after = self.steps.row_left("scrollbar-row-15").await.unwrap();
        assert!(y_after < y_before, "Vertical drag moves rows vertically");
        assert!(
            (x_after - x_scrolled).abs() <= 1.0,
            "Vertical thumb drag preserves horizontal offset"
        );
    }

    pub(super) async fn compare_horizontal_travel(&mut self) {
        self.steps.open().await;
        let r0 = self.steps.bounds("scrollbar-row-0").await;
        assert!((r0.height - 50.0).abs() <= 1.0);
        self.steps.scroll_right_end("scrollbar-rows").await;
        let std_right = self.steps.row_left("scrollbar-row-0").await.unwrap();

        self.steps.click("scrollbar-options").await;
        self.steps.click("scrollbar-opt-dataset").await;
        self.steps.click("scrollbar-dataset-wide").await;
        self.steps.scroll_right_end("scrollbar-rows").await;
        let wide_right = self.steps.row_left("scrollbar-row-0").await.unwrap();
        assert!(
            wide_right < std_right,
            "Wide travels further left than Standard"
        );
    }
}
