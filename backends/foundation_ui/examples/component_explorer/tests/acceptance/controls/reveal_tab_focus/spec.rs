//! Verify all `Reveal Tab Focus` acceptance scenarios against the Kit specification.

use super::{dsl::RevealTabFocusSteps, protocol::RevealTabFocusPanel};

pub(super) struct RevealTabFocusSpec<'a, P> {
    steps: RevealTabFocusSteps<'a, P>,
}

const FIELDS: [&str; 14] = [
    "reveal-tab-focus-field-1",
    "reveal-tab-focus-field-2",
    "reveal-tab-focus-field-3",
    "reveal-tab-focus-field-4",
    "reveal-tab-focus-field-5",
    "reveal-tab-focus-field-6",
    "reveal-tab-focus-field-7",
    "reveal-tab-focus-field-8",
    "reveal-tab-focus-field-9",
    "reveal-tab-focus-field-10",
    "reveal-tab-focus-field-11",
    "reveal-tab-focus-field-12",
    "reveal-tab-focus-field-13",
    "reveal-tab-focus-field-14",
];

impl<'a, P: RevealTabFocusPanel> RevealTabFocusSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self {
            steps: RevealTabFocusSteps::new(panel),
        }
    }

    pub(super) async fn open_nested_form(&mut self) {
        self.steps.open().await;
        for (idx, id) in FIELDS.iter().enumerate() {
            let n = idx + 1;
            assert!(self.steps.has_node(id).await, "Field {n} present");
            self.steps
                .expect_text(&format!("{id}-label"), &format!("Field {n}"))
                .await;
            self.steps
                .expect_placeholder(id, &format!("Value {n}"))
                .await;
        }
        assert!(
            !self.steps.has_node("reveal-tab-focus-reset").await,
            "No reset button in Kit gallery"
        );
    }

    pub(super) async fn tab_into_form(&mut self) {
        self.steps.open().await;
        self.steps.focus(FIELDS[0]).await;
        for _ in 0..4 {
            self.steps.press("tab").await;
        }
        self.steps.expect_focused(FIELDS[4]).await;
        self.steps.expect_row_visible(FIELDS[4]).await;
        self.steps.expect_placeholder(FIELDS[4], "Value 5").await;
    }

    pub(super) async fn tab_to_last_inner_field(&mut self) {
        self.steps.open().await;
        self.steps.focus(FIELDS[0]).await;
        for _ in 0..9 {
            self.steps.press("tab").await;
        }
        self.steps.expect_focused(FIELDS[9]).await;
        self.steps.expect_row_visible(FIELDS[9]).await;
        self.steps.expect_placeholder(FIELDS[9], "Value 10").await;
    }

    pub(super) async fn tab_out_of_form(&mut self) {
        self.steps.open().await;
        self.steps.focus(FIELDS[0]).await;
        for _ in 0..10 {
            self.steps.press("tab").await;
        }
        self.steps.expect_focused(FIELDS[10]).await;
        self.steps.expect_row_visible(FIELDS[10]).await;
    }

    pub(super) async fn back_into_form(&mut self) {
        self.steps.open().await;
        self.steps.focus(FIELDS[0]).await;
        for _ in 0..10 {
            self.steps.press("tab").await;
        }
        self.steps.press("shift-tab").await;
        self.steps.expect_focused(FIELDS[9]).await;
        self.steps.expect_row_visible(FIELDS[9]).await;
    }

    pub(super) async fn back_out_of_form(&mut self) {
        self.steps.open().await;
        self.steps.focus(FIELDS[0]).await;
        for _ in 0..4 {
            self.steps.press("tab").await;
        }
        self.steps.press("shift-tab").await;
        self.steps.expect_focused(FIELDS[3]).await;
        for id in &FIELDS[..4] {
            self.steps.expect_row_visible(id).await;
        }
    }

    pub(super) async fn read_headings(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_text("panel-title", "Reveal Tab Focus")
            .await;
        self.steps
            .expect_text(
                "panel-description",
                "Scroll areas keep the focused control in view during keyboard navigation.",
            )
            .await;
        self.steps
            .expect_text("reveal-tab-focus-heading", "Nested scroll areas")
            .await;
        self.steps
            .expect_text(
                "reveal-tab-focus-description",
                "Click Field 1, then press Tab or Shift+Tab. Fields 5–10 scroll inside the form.",
            )
            .await;
    }

    pub(super) async fn type_and_revisit_draft(&mut self) {
        self.steps.open().await;
        self.steps.focus(FIELDS[0]).await;
        for _ in 0..9 {
            self.steps.press("tab").await;
        }
        self.steps.expect_focused(FIELDS[9]).await;
        self.steps.type_text("Draft").await;
        self.steps.expect_draft(FIELDS[9], "Draft").await;

        for _ in 0..6 {
            self.steps.press("shift-tab").await;
        }
        self.steps.expect_focused(FIELDS[3]).await;

        for (step, field) in FIELDS.iter().enumerate().take(10).skip(4) {
            self.steps.press("tab").await;
            self.steps.expect_focused(field).await;
            self.steps.expect_row_visible(field).await;
            if step == 9 {
                self.steps.expect_draft(field, "Draft").await;
            } else {
                self.steps.expect_draft(field, "").await;
            }
        }
        for (idx, id) in FIELDS.iter().enumerate() {
            if idx != 9 {
                self.steps.expect_draft(id, "").await;
            }
        }
    }

    pub(super) async fn initial_position(&mut self) {
        self.steps.open().await;
        for id in &FIELDS[..4] {
            self.steps.expect_row_visible(id).await;
        }
        let inner = self.steps.bounds("reveal-tab-focus-inner").await;
        assert!(
            (inner.height - 112.0).abs() <= 2.0,
            "Inner scroll height is 112px, got {}",
            inner.height
        );
        let outer = self.steps.bounds("reveal-tab-focus-outer").await;
        let field5 = self.steps.bounds(FIELDS[4]).await;
        assert!(
            field5.bottom() > outer.bottom() || !self.steps.row_visible(FIELDS[4]).await,
            "Field 5 starts clipped at the bottom of the outer viewport"
        );
    }

    pub(super) async fn scroll_inside_form(&mut self) {
        self.steps.open().await;
        self.steps.focus(FIELDS[0]).await;
        for _ in 0..4 {
            self.steps.press("tab").await;
        }
        let inner_before = self.steps.bounds("reveal-tab-focus-inner").await;
        self.steps.scroll_inner_down().await;
        let inner_after = self.steps.bounds("reveal-tab-focus-inner").await;
        assert!(
            (inner_before.top - inner_after.top).abs() <= 2.0,
            "Inner scroll frame stays fixed while inner rows scroll: before={} after={}",
            inner_before.top,
            inner_after.top
        );
        self.steps.expect_row_visible(FIELDS[9]).await;
    }

    pub(super) async fn traverse_both_ways(&mut self) {
        self.steps.open().await;
        self.steps.focus(FIELDS[0]).await;
        for field in FIELDS.iter().skip(1) {
            self.steps.press("tab").await;
            self.steps.expect_focused(field).await;
            self.steps.expect_row_visible(field).await;
        }
        for idx in (0..13).rev() {
            self.steps.press("shift-tab").await;
            self.steps.expect_focused(FIELDS[idx]).await;
            self.steps.expect_row_visible(FIELDS[idx]).await;
        }
    }

    pub(super) async fn reveal_clipped_previous_field(&mut self) {
        self.steps.open().await;
        self.steps.focus(FIELDS[0]).await;
        for _ in 0..9 {
            self.steps.press("tab").await;
        }
        // Tabbing to Field 10 clips Field 5 above, then Shift+Tab to Field 9 and Field 8
        // or scrolling inner down while Field 9 is focused ensures Field 8 is revealed on Shift+Tab.
        self.steps.press("shift-tab").await;
        self.steps.expect_focused(FIELDS[8]).await;
        self.steps.press("shift-tab").await;
        self.steps.expect_focused(FIELDS[7]).await;
        self.steps.expect_row_visible(FIELDS[7]).await;
    }
}
