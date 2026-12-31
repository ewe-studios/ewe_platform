//! Define the Resizable acceptance scenarios shared across desktop modes.

use super::{
    dsl::ResizableSteps,
    protocol::{Input, ResizablePanel},
};

pub(super) struct ResizableSpec<'a, P> {
    panel: &'a mut P,
}

fn near(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() <= 1.0
}

impl<'a, P: ResizablePanel> ResizableSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open_resizable(&mut self) {
        let mut s = ResizableSteps::new(self.panel);
        s.open().await;
        s.expect_text("resizable-nested-left-label", "Left (120px .. 300px)")
            .await;
        s.expect_text("resizable-nested-center-top-label", "Center")
            .await;
        s.expect_text("resizable-nested-right-label", "Right").await;
        s.expect_text("resizable-nested-center-mid-label", "Center")
            .await;
        s.expect_text("resizable-nested-bottom-label", "Bottom (80px .. 150px)")
            .await;

        s.expect_text("resizable-growing-left-label", "Left 2")
            .await;
        s.expect_text("resizable-growing-right-label", "Right (Grow)")
            .await;
        assert!(s.has_node("resizable-flex-group").await);
        assert!(s.has_node("resizable-programmatic-group").await);

        // Verify all 9 pointer bands span 9px with a single centered 1px rule and no thick grip.
        s.act(Input::HoverPoint(271.0, 61.0)).await;
        let quads = s.quads().await;
        for (name, horizontal_line) in [
            ("resizable-nested-left-divider", false),
            ("resizable-nested-right-divider", false),
            ("resizable-nested-top-divider", true),
            ("resizable-nested-bottom-divider", true),
            ("resizable-growing-divider", false),
            ("resizable-flex-left-divider", false),
            ("resizable-flex-right-divider", false),
            ("resizable-prog-left-divider", false),
            ("resizable-prog-right-divider", false),
        ] {
            let band = s.bounds(name).await;
            if horizontal_line {
                assert!(near(band.height, 9.0), "{name} band height {}", band.height);
                let center_y = band.top + 4.0;
                assert!(
                    quads.iter().any(|q| near(q.height, 1.0)
                        && (q.top - center_y).abs() <= 1.0
                        && q.width >= band.width - 2.0),
                    "Missing 1px horizontal rule for {name}"
                );
                assert!(
                    !quads.iter().any(|q| near(q.height, 3.0)
                        && (q.top - band.top).abs() <= 6.0
                        && q.width <= 46.0),
                    "Unexpected resting grip on {name}"
                );
            } else {
                assert!(near(band.width, 9.0), "{name} band width {}", band.width);
                let center_x = band.left + 4.0;
                assert!(
                    quads.iter().any(|q| near(q.width, 1.0)
                        && (q.left - center_x).abs() <= 1.0
                        && q.height >= band.height - 2.0),
                    "Missing 1px vertical rule for {name}"
                );
                assert!(
                    !quads.iter().any(|q| near(q.width, 3.0)
                        && (q.left - band.left).abs() <= 6.0
                        && q.height <= 46.0),
                    "Unexpected resting grip on {name}"
                );
            }
        }
    }

    pub(super) async fn drag_nested_left_past_minimum(&mut self) {
        let mut s = ResizableSteps::new(self.panel);
        s.open().await;
        s.drag("resizable-nested-left-divider", -100.0, 0.0).await;
        let left = s.bounds("resizable-nested-left").await;
        assert!(near(left.width, 120.0), "Left stopped at {}", left.width);
    }

    pub(super) async fn drag_nested_left_beyond_maximum(&mut self) {
        let mut s = ResizableSteps::new(self.panel);
        s.open().await;
        s.drag("resizable-nested-left-divider", 250.0, 0.0).await;
        let left = s.bounds("resizable-nested-left").await;
        assert!(near(left.width, 300.0), "Left stopped at {}", left.width);
    }

    pub(super) async fn drag_nested_bottom_toward_bottom(&mut self) {
        let mut s = ResizableSteps::new(self.panel);
        s.open().await;
        s.drag("resizable-nested-bottom-divider", 0.0, -100.0).await;
        let enlarged = s.bounds("resizable-nested-bottom").await;
        assert!(near(enlarged.height, 180.0));
        s.drag("resizable-nested-bottom-divider", 0.0, 200.0).await;
        let clamped = s.bounds("resizable-nested-bottom").await;
        assert!(
            near(clamped.height, 80.0),
            "Bottom stopped at {}",
            clamped.height
        );
    }

    pub(super) async fn drag_nested_bottom_past_printed_limit(&mut self) {
        let mut s = ResizableSteps::new(self.panel);
        s.open().await;
        let before_mid = s.bounds("resizable-nested-center-mid").await;
        s.drag("resizable-nested-bottom-divider", 0.0, -100.0).await;
        let bottom = s.bounds("resizable-nested-bottom").await;
        let after_mid = s.bounds("resizable-nested-center-mid").await;
        assert!(
            near(bottom.height, 180.0),
            "Bottom height {}",
            bottom.height
        );
        assert!(near(before_mid.height - after_mid.height, 100.0));
        s.expect_text("resizable-nested-bottom-label", "Bottom (80px .. 150px)")
            .await;
    }

    pub(super) async fn widen_growing_left_2(&mut self) {
        let mut s = ResizableSteps::new(self.panel);
        s.open().await;
        let right_before = s.bounds("resizable-growing-right").await;
        s.drag("resizable-growing-divider", 70.0, 0.0).await;
        let left = s.bounds("resizable-growing-left").await;
        let right_after = s.bounds("resizable-growing-right").await;
        let divider = s.bounds("resizable-growing-divider").await;
        assert!(near(left.width, 270.0));
        assert!(near(right_before.width - right_after.width, 70.0));
        assert!(divider.left + 4.0 <= right_after.left + 1.0);
    }

    pub(super) async fn choose_hide_left_fixed(&mut self) {
        let mut s = ResizableSteps::new(self.panel);
        s.open().await;
        let center_before = s.bounds("resizable-flex-center").await;
        let right_before = s.bounds("resizable-flex-right").await;
        assert!(near(right_before.width, 280.0));
        assert!(s.act(Input::Enter("resizable-flex-toggle-left")).await);
        assert!(!s.has_node("resizable-flex-left").await);
        assert!(!s.has_node("resizable-flex-left-divider").await);
        let center_after = s.bounds("resizable-flex-center").await;
        let right_after = s.bounds("resizable-flex-right").await;
        assert!(near(center_after.width - center_before.width, 200.0));
        assert!(near(right_after.width, 280.0));
    }

    pub(super) async fn choose_show_left_fixed(&mut self) {
        let mut s = ResizableSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("resizable-flex-toggle-left")).await);
        assert!(s.act(Input::Enter("resizable-flex-toggle-left")).await);
        let left = s.bounds("resizable-flex-left").await;
        let right = s.bounds("resizable-flex-right").await;
        assert!(near(left.width, 200.0));
        assert!(near(right.width, 280.0));
    }

    pub(super) async fn choose_compact_left(&mut self) {
        let mut s = ResizableSteps::new(self.panel);
        s.open().await;
        let center_before = s.bounds("resizable-programmatic-center").await;
        assert!(s.act(Input::Enter("resizable-prog-compact-left")).await);
        let left = s.bounds("resizable-programmatic-left").await;
        let center_after = s.bounds("resizable-programmatic-center").await;
        assert!(near(left.width, 100.0));
        assert!(near(center_after.width - center_before.width, 100.0));
    }

    pub(super) async fn choose_reset_left(&mut self) {
        let mut s = ResizableSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("resizable-prog-compact-left")).await);
        assert!(s.act(Input::Enter("resizable-prog-reset-left")).await);
        let left = s.bounds("resizable-programmatic-left").await;
        assert!(near(left.width, 200.0));
    }

    pub(super) async fn choose_compact_right(&mut self) {
        let mut s = ResizableSteps::new(self.panel);
        s.open().await;
        let center_before = s.bounds("resizable-programmatic-center").await;
        assert!(s.act(Input::Enter("resizable-prog-compact-right")).await);
        let left = s.bounds("resizable-programmatic-left").await;
        let center_after = s.bounds("resizable-programmatic-center").await;
        let right = s.bounds("resizable-programmatic-right").await;
        assert!(near(right.width, 100.0));
        assert!(near(center_after.width - center_before.width, 100.0));
        assert!(near(left.width, 200.0));
    }

    pub(super) async fn choose_reset_right(&mut self) {
        let mut s = ResizableSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("resizable-prog-compact-right")).await);
        assert!(s.act(Input::Enter("resizable-prog-reset-right")).await);
        let right = s.bounds("resizable-programmatic-right").await;
        assert!(near(right.width, 200.0));
    }

    pub(super) async fn compare_visible_headings_and_descriptions(&mut self) {
        let mut s = ResizableSteps::new(self.panel);
        s.open().await;
        s.expect_text("panel-title", "Resizable").await;
        s.expect_text("panel-description", "The resizable panels.")
            .await;
        s.expect_text("resizable-nested-heading", "Nested Panels")
            .await;
        s.expect_text(
            "resizable-nested-description",
            "Combines horizontal and vertical splits with constrained panel sizes.",
        )
        .await;
        s.expect_text("resizable-growing-heading", "Growing Panel")
            .await;
        s.expect_text(
            "resizable-growing-description",
            "A flexible panel absorbs the space left by a constrained neighbor.",
        )
        .await;
        s.expect_text("resizable-flex-heading", "Flex Behavior")
            .await;
        s.expect_text(
            "resizable-flex-description",
            "Compare fixed and growing panels while toggling visibility.",
        )
        .await;
        s.expect_text("resizable-programmatic-heading", "Programmatic Resize")
            .await;
        s.expect_text(
            "resizable-programmatic-description",
            "Panel sizes can be changed by actions as well as dragging.",
        )
        .await;
    }

    pub(super) async fn compare_nested_rows(&mut self) {
        let mut s = ResizableSteps::new(self.panel);
        s.open().await;
        let left = s.bounds("resizable-nested-left").await;
        let center_top = s.bounds("resizable-nested-center-top").await;
        let right = s.bounds("resizable-nested-right").await;
        let center_mid = s.bounds("resizable-nested-center-mid").await;
        let bottom = s.bounds("resizable-nested-bottom").await;
        assert!(near(left.top, center_top.top) && near(center_top.top, right.top));
        assert!(near(left.width, 150.0));
        assert!(near(right.width, 300.0));
        assert!(center_mid.top > left.top + left.height);
        assert!(bottom.top > center_mid.top + center_mid.height);
        assert!(near(bottom.height, 80.0));
    }

    pub(super) async fn reach_upper_limit_of_left_2(&mut self) {
        let mut s = ResizableSteps::new(self.panel);
        s.open().await;
        s.drag("resizable-growing-divider", 300.0, 0.0).await;
        let left = s.bounds("resizable-growing-left").await;
        let right = s.bounds("resizable-growing-right").await;
        assert!(near(left.width, 400.0));
        assert!(right.width > 0.0);
    }

    pub(super) async fn reach_lower_limit_of_left_2(&mut self) {
        let mut s = ResizableSteps::new(self.panel);
        s.open().await;
        s.drag("resizable-growing-divider", 250.0, 0.0).await;
        let right_at_400 = s.bounds("resizable-growing-right").await;
        s.drag("resizable-growing-divider", -300.0, 0.0).await;
        let left = s.bounds("resizable-growing-left").await;
        let right_at_200 = s.bounds("resizable-growing-right").await;
        assert!(near(left.width, 200.0));
        assert!(near(right_at_200.width - right_at_400.width, 200.0));
    }

    pub(super) async fn switch_to_growing_side_panes(&mut self) {
        let mut s = ResizableSteps::new(self.panel);
        s.open().await;
        s.expect_text("resizable-flex-toggle-mode", "Use flex_none: ON")
            .await;
        assert!(s.act(Input::Enter("resizable-flex-toggle-mode")).await);
        s.expect_text("resizable-flex-toggle-mode", "Use flex_none: OFF")
            .await;
    }

    pub(super) async fn hide_growing_left_pane(&mut self) {
        let mut s = ResizableSteps::new(self.panel);
        s.open().await;
        let center_before = s.bounds("resizable-flex-center").await;
        let right_before = s.bounds("resizable-flex-right").await;
        assert!(s.act(Input::Enter("resizable-flex-toggle-mode")).await);
        assert!(s.act(Input::Enter("resizable-flex-toggle-left")).await);
        let center_after = s.bounds("resizable-flex-center").await;
        let right_after = s.bounds("resizable-flex-right").await;
        assert!(near(center_after.width - center_before.width, 100.0));
        assert!(near(right_after.width - right_before.width, 100.0));
        s.expect_text("resizable-flex-toggle-left", "Show Left")
            .await;
    }

    pub(super) async fn restore_growing_left_pane(&mut self) {
        let mut s = ResizableSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("resizable-flex-toggle-mode")).await);
        assert!(s.act(Input::Enter("resizable-flex-toggle-left")).await);
        let center_hidden = s.bounds("resizable-flex-center").await;
        let right_hidden = s.bounds("resizable-flex-right").await;
        assert!(s.act(Input::Enter("resizable-flex-toggle-left")).await);
        let left = s.bounds("resizable-flex-left").await;
        let center = s.bounds("resizable-flex-center").await;
        let right = s.bounds("resizable-flex-right").await;
        assert!(left.left < center.left);
        assert!(center.width < center_hidden.width);
        assert!(right.width < right_hidden.width);
    }

    pub(super) async fn read_programmatic_controls(&mut self) {
        let mut s = ResizableSteps::new(self.panel);
        s.open().await;
        let b1 = s.bounds("resizable-prog-compact-left").await;
        let b2 = s.bounds("resizable-prog-reset-left").await;
        let b3 = s.bounds("resizable-prog-compact-right").await;
        let b4 = s.bounds("resizable-prog-reset-right").await;
        assert!(b1.left < b2.left && b2.left < b3.left && b3.left < b4.left);
        let left = s.bounds("resizable-programmatic-left").await;
        let right = s.bounds("resizable-programmatic-right").await;
        assert!(near(left.width, 200.0));
        assert!(near(right.width, 200.0));
        s.expect_text("resizable-programmatic-center-label", "Center (grow)")
            .await;
    }

    pub(super) async fn stop_shrinking_fixed_right_pane(&mut self) {
        let mut s = ResizableSteps::new(self.panel);
        s.open().await;
        let center_before = s.bounds("resizable-flex-center").await;
        s.drag("resizable-flex-right-divider", 120.0, 0.0).await;
        let left = s.bounds("resizable-flex-left").await;
        let center_after = s.bounds("resizable-flex-center").await;
        let right = s.bounds("resizable-flex-right").await;
        assert!(near(right.width, 200.0));
        assert!(near(center_after.width - center_before.width, 80.0));
        assert!(near(left.width, 200.0));
    }
}
