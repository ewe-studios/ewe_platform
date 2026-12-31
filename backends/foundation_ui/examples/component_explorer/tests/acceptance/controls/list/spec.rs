//! Verify all `List` acceptance scenarios against the Kit specification.

use super::{dsl::ListSteps, protocol::ListPanel};

const EXPECTED_COMPANY_ROWS: &[(usize, usize, &str, &str, &str, &str)] = &[
    (
        1,
        1,
        "Staffing and Recruiting",
        "Feeney and Hartmann Group",
        "951.77",
        "-11.12%",
    ),
    (
        2,
        1,
        "Staffing and Recruiting",
        "Veum Group",
        "66.80",
        "31.78%",
    ),
    (
        5,
        4,
        "Commercial Real Estate",
        "Brekke and Witting Group",
        "743.29",
        "-16.81%",
    ),
    (
        6,
        5,
        "Program Development",
        "Rippin and Yost and Sons",
        "240.26",
        "30.28%",
    ),
    (
        7,
        6,
        "Fine Art",
        "Littel and Harris Group",
        "451.83",
        "-49.87%",
    ),
    (8, 7, "Printing", "Ortiz Inc", "325.11", "-66.98%"),
    (9, 7, "Printing", "Hand and Rippin LLC", "724.78", "-94.14%"),
    (10, 7, "Printing", "Stiedemann LLC", "548.54", "-71.94%"),
    (
        11,
        8,
        "Education Management",
        "Marks and Morar Inc",
        "696.07",
        "11.70%",
    ),
    (
        12,
        8,
        "Education Management",
        "Considine and Gleason and Sons",
        "361.33",
        "-13.51%",
    ),
    (
        13,
        9,
        "Higher Education",
        "Ryan and Mante and Sons",
        "309.06",
        "-20.46%",
    ),
    (
        14,
        10,
        "Writing and Editing",
        "McDermott and Hessel Inc",
        "452.60",
        "15.42%",
    ),
    (
        15,
        10,
        "Writing and Editing",
        "Veum Group",
        "40.19",
        "29.78%",
    ),
    (
        16,
        10,
        "Writing and Editing",
        "D'Amore and Gerlach and Sons",
        "855.77",
        "17.33%",
    ),
    (17, 11, "Chemicals", "Lockman LLC", "799.58", "20.85%"),
];

const EXPECTED_SECTION_COUNTS: &[(usize, usize)] = &[
    (1, 2),
    (4, 1),
    (5, 1),
    (6, 1),
    (7, 3),
    (8, 2),
    (9, 1),
    (10, 3),
];

pub(super) struct ListSpec<'a, P> {
    steps: ListSteps<'a, P>,
}

impl<'a, P: ListPanel> ListSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self {
            steps: ListSteps::new(panel),
        }
    }

    pub(super) async fn open_list_kit_light(&mut self) {
        self.steps.open().await;
        self.steps.expect_text("panel-title", "List").await;
        self.steps
            .expect_text("panel-description", "A list displays a series of items.")
            .await;

        let goto = self.steps.bounds("list-goto").await;
        let opts = self.steps.bounds("list-options").await;
        let frame = self.steps.bounds("list-frame").await;
        assert!(goto.right() <= opts.left + 1.0);
        assert!(opts.bottom() <= frame.top + 1.0);

        self.steps
            .expect_icon_suffix("list-search-icon", "search.svg")
            .await;
        self.steps
            .expect_placeholder("list-search", "Search...")
            .await;
        assert!(!self.steps.has_node("list-search-clear").await);

        for &(idx, sec, industry, name, price, change) in EXPECTED_COMPANY_ROWS {
            let row_id = format!("list-row-company-{idx}");
            assert_eq!(self.steps.selected(&row_id).await, Some(false));
            self.steps
                .expect_icon_suffix(&format!("list-section-{sec}-icon"), "folder.svg")
                .await;
            self.steps
                .expect_text(
                    &format!("list-section-{sec}-title"),
                    &format!("{industry}  (section: {sec})"),
                )
                .await;
            self.steps
                .expect_text(&format!("{row_id}-name"), name)
                .await;
            self.steps
                .expect_text(&format!("{row_id}-price"), price)
                .await;
            self.steps
                .expect_text(&format!("{row_id}-change"), change)
                .await;
        }
        for hidden in [0, 2, 3] {
            assert!(
                !self
                    .steps
                    .has_node(&format!("list-section-{hidden}-header"))
                    .await
            );
        }
        for &(sec, count) in EXPECTED_SECTION_COUNTS {
            self.steps
                .expect_text(
                    &format!("list-section-{sec}-footer"),
                    &format!("Total {count} items in section."),
                )
                .await;
        }
        assert_eq!(
            self.steps
                .text_color("list-row-company-1-change")
                .await
                .as_deref(),
            Some("#dc2626")
        );
        assert_eq!(
            self.steps
                .text_color("list-row-company-2-change")
                .await
                .as_deref(),
            Some("#16a34a")
        );
    }

    pub(super) async fn five_company_sections_and_zero_change(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_text("list-row-c1-name", "Feeney and Hartmann Group")
            .await;
        self.steps.expect_text("list-row-c1-price", "951.77").await;
        self.steps
            .expect_text("list-row-c1-change", "-11.12%")
            .await;
        self.steps
            .expect_text("list-row-c6-name", "Veum Group")
            .await;
        self.steps.expect_text("list-row-c6-price", "66.80").await;
        self.steps.expect_text("list-row-c6-change", "31.78%").await;
        self.steps
            .expect_text("list-section-1-footer", "Total 2 items in section.")
            .await;
        for hidden in [0, 2, 3] {
            assert!(
                !self
                    .steps
                    .has_node(&format!("list-section-{hidden}-header"))
                    .await
            );
        }
    }

    pub(super) async fn flat_zero_change(&mut self) {
        self.steps.open().await;
        self.steps.expect_text("list-row-zero-price", "40.00").await;
        self.steps
            .expect_text("list-row-zero-change", "0.00%")
            .await;
        assert_eq!(
            self.steps
                .text_color("list-row-zero-change")
                .await
                .as_deref(),
            Some("#171717")
        );
    }

    pub(super) async fn open_menus(&mut self) {
        self.steps.open().await;
        self.steps.click("list-goto").await;
        let g0 = self.steps.bounds("list-goto-top").await;
        let g1 = self.steps.bounds("list-goto-selected").await;
        let g2 = self.steps.bounds("list-goto-section-5-row-1").await;
        let g3 = self.steps.bounds("list-goto-bottom").await;
        assert!(
            g0.bottom() <= g1.top + 1.0
                && g1.bottom() <= g2.top + 1.0
                && g2.bottom() <= g3.top + 1.0
        );
        self.steps
            .expect_text("list-goto-section-5-row-1", "Section 5, Row 1")
            .await;

        self.steps.click("list-options").await;
        assert_eq!(self.steps.checked("list-opt-selectable").await, Some(true));
        assert_eq!(self.steps.checked("list-opt-searchable").await, Some(true));
        assert_eq!(self.steps.checked("list-opt-loading").await, Some(false));
        assert_eq!(self.steps.checked("list-opt-lazy-load").await, Some(false));
        assert_eq!(self.steps.checked("list-opt-draggable").await, Some(false));
    }

    pub(super) async fn search_trim_empty_and_toggle(&mut self) {
        self.steps.open().await;
        self.steps.type_search("  vEuM  ").await;
        self.steps
            .expect_text("list-section-1-footer", "Total 1 items in section.")
            .await;
        self.steps
            .expect_text("list-row-c6-name", "Veum Group")
            .await;
        self.steps.expect_text("list-row-c6-price", "66.80").await;
        self.steps.expect_text("list-row-c6-change", "31.78%").await;
        assert_eq!(self.steps.selected("list-row-c6").await, Some(true));
        assert!(!self.steps.has_node("list-row-c1").await);

        self.steps.type_search("zzzz").await;
        self.steps
            .expect_icon_suffix("list-empty-icon", "inbox.svg")
            .await;
        assert!(!self.steps.has_node("list-section-1-header").await);
        self.steps.click("list-options").await;
        self.steps.click("list-opt-lazy-load").await;
        self.steps.scroll_bottom("list-rows").await;
        assert!(self.steps.has_node("list-empty-icon").await);
        assert!(!self.steps.has_node("list-loading-row-0").await);

        self.steps.type_search("Fine Art").await;
        assert!(self.steps.has_node("list-empty-icon").await);
        self.steps.click("list-search-clear").await;
        self.steps.expect_draft("list-search", "").await;
        assert_eq!(self.steps.selected("list-row-c1").await, Some(true));

        self.steps.click("list-options").await;
        self.steps.click("list-opt-searchable").await;
        assert!(!self.steps.has_node("list-search").await);
        assert!(self.steps.has_node("list-row-c1").await);
        self.steps.click("list-options").await;
        self.steps.click("list-opt-searchable").await;
        assert!(self.steps.has_node("list-search").await);
    }

    pub(super) async fn search_two_veums_and_preserve_query(&mut self) {
        self.steps.open().await;
        self.steps.type_search("Veum").await;
        self.steps.expect_text("list-row-c6-price", "66.80").await;
        self.steps
            .expect_text("list-row-veum-10-price", "40.19")
            .await;
        assert_eq!(self.steps.selected("list-row-c6").await, Some(true));

        self.steps.click("list-row-veum-10").await;
        assert_eq!(self.steps.selected("list-row-c6").await, Some(false));
        assert_eq!(self.steps.selected("list-row-veum-10").await, Some(true));

        self.steps.click("list-options").await;
        self.steps.click("list-opt-searchable").await;
        assert!(!self.steps.has_node("list-search").await);
        self.steps.click("list-options").await;
        self.steps.click("list-opt-searchable").await;
        self.steps.expect_draft("list-search", "Veum").await;
        self.steps
            .expect_text("list-row-veum-10-price", "40.19")
            .await;

        self.steps.click("list-goto").await;
        let top_before = self.steps.bounds("list-row-c6").await.top;
        self.steps.click("list-goto-bottom").await;
        let top_after = self.steps.bounds("list-row-c6").await.top;
        assert!((top_before - top_after).abs() <= 1.0);
    }

    pub(super) async fn go_to_harbor_labs_selected_top_bottom(&mut self) {
        self.steps.open().await;
        self.steps.click("list-row-c6").await;
        self.steps.click("list-goto").await;
        self.steps.click("list-goto-section-5-row-1").await;
        let vp = self.steps.bounds("list-rows").await;
        let harbor = self.steps.bounds("list-row-harbor").await;
        assert!((harbor.center_y() - vp.center_y()).abs() <= 24.0);

        self.steps.click("list-goto").await;
        self.steps.click("list-goto-top").await;
        let c1 = self.steps.bounds("list-row-c1").await;
        assert!(c1.top >= vp.top - 2.0 && c1.top <= vp.top + 48.0);
        assert_eq!(self.steps.selected("list-row-c6").await, Some(true));

        self.steps.click("list-goto").await;
        self.steps.click("list-goto-bottom").await;
        self.steps
            .expect_text("list-row-gallery-24-name", "Gallery 24")
            .await;
        self.steps
            .expect_text("list-section-6-footer", "Total 25 items in section.")
            .await;

        self.steps.click("list-goto").await;
        self.steps.click("list-goto-selected").await;
        assert_eq!(self.steps.selected("list-row-c6").await, Some(true));
    }

    pub(super) async fn keyboard_selection_and_right_click(&mut self) {
        self.steps.open().await;
        self.steps.press("down").await;
        assert_eq!(self.steps.selected("list-row-c1").await, Some(true));
        self.steps.press("up").await;
        assert_eq!(self.steps.selected("list-row-c7").await, Some(true));
        self.steps.press("down").await;
        assert_eq!(self.steps.selected("list-row-c1").await, Some(true));
        self.steps.press("down").await;
        assert_eq!(self.steps.selected("list-row-c6").await, Some(true));
        self.steps.press("down").await;
        assert_eq!(self.steps.selected("list-row-c4").await, Some(true));

        self.steps.press("escape").await;
        assert_eq!(self.steps.selected("list-row-c4").await, Some(false));
        self.steps.press("up").await;
        assert_eq!(self.steps.selected("list-row-c7").await, Some(true));

        self.steps.click("list-row-c6").await;
        self.steps.right_click("list-row-c1").await;
        assert_eq!(self.steps.selected("list-row-c6").await, Some(true));
        assert_eq!(self.steps.selected("list-row-c1").await, Some(false));
        self.steps.click_outside().await;
        assert_eq!(self.steps.selected("list-row-c6").await, Some(true));

        self.steps.press("enter").await;
        self.steps.press("cmd-enter").await;
        self.steps.press("ctrl-enter").await;
        assert_eq!(self.steps.selected("list-row-c6").await, Some(true));

        self.steps.click("list-options").await;
        self.steps.click("list-opt-selectable").await;
        self.steps.click("list-row-c7").await;
        self.steps.press("down").await;
        assert_eq!(self.steps.selected("list-row-c6").await, Some(true));
        assert_eq!(self.steps.selected("list-row-c7").await, Some(false));
        self.steps.click("list-options").await;
        assert_eq!(self.steps.checked("list-opt-selectable").await, Some(false));
        self.steps.click("list-opt-selectable").await;
        self.steps.click("list-row-c7").await;
        assert_eq!(self.steps.selected("list-row-c7").await, Some(true));
    }

    pub(super) async fn loading_skeletons_and_initial_refresh(&mut self) {
        self.steps.open().await;
        self.steps.click("list-options").await;
        self.steps.click("list-opt-loading").await;
        assert!(self.steps.has_node("list-search").await);
        for index in 0..3 {
            let id = format!("list-loading-row-{index}");
            assert_eq!(self.steps.enabled(&id).await, Some(false));
            assert!(self.steps.has_node(&format!("{id}-bar-1")).await);
            assert!(self.steps.has_node(&format!("{id}-bar-2")).await);
        }
        assert!(!self.steps.has_node("list-row-c1").await);
        self.steps.press("down").await;
        self.steps.click("list-options").await;
        self.steps.click("list-opt-loading").await;
        self.steps.expect_text("list-row-c1-price", "951.77").await;

        self.steps.wait_one_second().await;
        self.steps.expect_text("list-row-c1-price", "960.00").await;
        self.steps.expect_text("list-row-c1-change", "-5.50%").await;
        self.steps
            .expect_text("list-row-c1-name", "Feeney and Hartmann Group")
            .await;
        self.steps.wait_one_second().await;
        self.steps.expect_text("list-row-c1-price", "960.00").await;
    }

    pub(super) async fn lazy_load_threshold(&mut self) {
        self.steps.open().await;
        self.steps.wait_one_second().await;
        self.steps.click("list-options").await;
        self.steps.click("list-opt-lazy-load").await;

        // Scroll partway down where >150 entries remain, wait 1s, ensure no extra batch loaded yet.
        self.steps.scroll_by("list-rows", -200.0).await;
        self.steps.wait_one_second().await;
        assert!(!self.steps.has_node("list-row-studio-201").await);

        // Scroll to the bottom within 150 remaining and wait 1s for the 200-record batch.
        self.steps.scroll_bottom("list-rows").await;
        self.steps.wait_one_second().await;
        self.steps.scroll_bottom("list-rows").await;
        self.steps
            .expect_text("list-section-6-footer", "Total 400 items in section.")
            .await;
        self.steps
            .expect_text("list-row-studio-400-name", "Studio 400")
            .await;
        self.steps.click("list-goto").await;
        self.steps.click("list-goto-top").await;
        self.steps
            .expect_text("list-row-studio-1-name", "Studio 1")
            .await;
    }

    pub(super) async fn lazy_load_group_filter(&mut self) {
        self.steps.open().await;
        self.steps.type_search("Group").await;
        self.steps
            .expect_text("list-section-6-footer", "Total 1 items in section.")
            .await;
        self.steps.click("list-options").await;
        self.steps.click("list-opt-lazy-load").await;
        self.steps.scroll_bottom("list-rows").await;
        self.steps.wait_one_second().await;
        self.steps
            .expect_text("list-section-6-footer", "Total 2 items in section.")
            .await;
        self.steps
            .expect_text("list-section-1-footer", "Total 2 items in section.")
            .await;
        assert!(self.steps.has_node("list-row-fine-group").await);
    }

    pub(super) async fn lazy_load_stop_cap(&mut self) {
        self.steps.open().await;
        self.steps.click("list-options").await;
        self.steps.click("list-opt-lazy-load").await;
        self.steps.scroll_bottom("list-rows").await;
        self.steps.wait_one_second().await;
        self.steps.scroll_bottom("list-rows").await;
        self.steps
            .expect_text("list-section-6-footer", "Total 6099 items in section.")
            .await;
        self.steps.scroll_bottom("list-rows").await;
        self.steps.wait_one_second().await;
        self.steps
            .expect_text("list-section-6-footer", "Total 6099 items in section.")
            .await;
    }

    pub(super) async fn drag_reorder_and_cancel(&mut self) {
        self.steps.open().await;
        self.steps.click("list-options").await;
        self.steps.click("list-opt-draggable").await;

        self.steps
            .hover_drag_above("list-row-c6", "list-row-c1")
            .await;
        assert!(self.steps.has_blue_insertion_line("list-row-c1").await);
        self.steps
            .hover_drag_below("list-row-c6", "list-row-c1")
            .await;
        assert!(!self.steps.has_blue_insertion_line("list-row-c1").await);
        self.steps.cancel_drag().await;

        self.steps.drag_outside("list-row-c6").await;
        let c1_before = self.steps.bounds("list-row-c1").await.top;
        let c6_before = self.steps.bounds("list-row-c6").await.top;
        assert!(c1_before < c6_before);

        self.steps.drag_above("list-row-c6", "list-row-c1").await;
        let c6_after = self.steps.bounds("list-row-c6").await.top;
        let c1_after = self.steps.bounds("list-row-c1").await.top;
        assert!(c6_after < c1_after, "Veum Group moves ahead of Feeney");
        self.steps
            .expect_text("list-section-1-footer", "Total 2 items in section.")
            .await;

        self.steps.drag_below("list-row-c6", "list-row-c1").await;
        let c1_restored = self.steps.bounds("list-row-c1").await.top;
        let c6_restored = self.steps.bounds("list-row-c6").await.top;
        assert!(c1_restored < c6_restored, "Feeney returns before Veum");
        self.steps.drag_above("list-row-c6", "list-row-c1").await;

        self.steps.type_search("Group").await;
        let c1_reset = self.steps.bounds("list-row-c1").await.top;
        let c6_reset = self.steps.bounds("list-row-c6").await.top;
        assert!(c1_reset < c6_reset, "Search restores original group order");
    }
}
