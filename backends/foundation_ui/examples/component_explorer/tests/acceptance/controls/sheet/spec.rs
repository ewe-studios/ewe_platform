//! Define the Sheet acceptance scenarios shared across desktop modes.

use super::{
    dsl::SheetSteps,
    protocol::{Input, SheetPanel},
};

pub(super) struct SheetSpec<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: SheetPanel> SheetSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open_sheet(&mut self) {
        let mut s = SheetSteps::new(self.panel);
        s.open_panel().await;
        let options = s.bounds("sheet-options").await;
        let left = s.bounds("sheet-open-left").await;
        let top = s.bounds("sheet-open-top").await;
        let right = s.bounds("sheet-open-right").await;
        let bottom = s.bounds("sheet-open-bottom").await;
        let scrollable = s.bounds("sheet-open-scrollable").await;
        let focus_action = s.bounds("sheet-test-action").await;
        assert!(options.top < left.top);
        if s.enforces_desktop_px() {
            assert!(left.left < top.left && top.left < right.left && right.left < bottom.left);
        } else {
            assert!(left.width > 0.0 && top.width > 0.0 && right.width > 0.0 && bottom.width > 0.0);
        }
        assert!(bottom.top < scrollable.top && scrollable.top < focus_action.top);
    }

    pub(super) async fn physical_placements(&mut self) {
        let mut s = SheetSteps::new(self.panel);
        s.open_panel().await;
        let vp = s.viewport().await;

        let desktop_px = s.enforces_desktop_px();

        s.act(Input::OpenLeft).await;
        let left = s.bounds("sheet-panel").await;
        if desktop_px {
            assert!((left.left - vp.left).abs() <= 1.0);
            assert!((left.width - 400.0).abs() <= 1.0);
        } else {
            assert!((left.left - vp.left).abs() <= 8.0);
            assert!(left.width > 0.0 && left.width <= vp.width);
        }
        s.expect_present("sheet-name-input", true).await;
        s.expect_present("sheet-dob-toggle", true).await;
        s.act(Input::CancelSheet).await;

        s.act(Input::OpenTop).await;
        let top = s.bounds("sheet-panel").await;
        if desktop_px {
            assert!((top.top - vp.top).abs() <= 1.0);
            assert!((top.height - 540.0).abs() <= 1.0);
        } else {
            assert!(top.height > 0.0 && top.top < vp.height / 2.0);
        }
        s.act(Input::CancelSheet).await;

        s.act(Input::OpenRight).await;
        let right = s.bounds("sheet-panel").await;
        if desktop_px {
            assert!(((right.left + right.width) - (vp.left + vp.width)).abs() <= 1.0);
            assert!((right.width - 400.0).abs() <= 1.0);
        } else {
            assert!(((right.left + right.width) - (vp.left + vp.width)).abs() <= 8.0);
            assert!(right.width > 0.0 && right.width <= vp.width);
        }
        s.act(Input::CancelSheet).await;

        s.act(Input::OpenBottom).await;
        let bottom = s.bounds("sheet-panel").await;
        if desktop_px {
            assert!(((bottom.top + bottom.height) - (vp.top + vp.height)).abs() <= 1.0);
            assert!((bottom.height - 540.0).abs() <= 1.0);
        } else {
            assert!(bottom.height > 0.0 && bottom.top + bottom.height >= vp.height - 160.0);
        }
        s.act(Input::CancelSheet).await;
    }

    pub(super) async fn search_and_empty_list(&mut self) {
        let mut s = SheetSteps::new(self.panel);
        s.open_panel().await;
        s.act(Input::OpenRight).await;
        if s.enforces_desktop_px() {
            s.expect_count("sheet-food-row-", 49).await;
        } else {
            s.expect_count_at_least("sheet-food-row-", 8).await;
        }

        s.act(Input::SearchFood("Sushi")).await;
        s.expect_count("sheet-food-row-", 1).await;
        s.expect_present("sheet-food-row-43", true).await;

        s.act(Input::SearchFood("sUsHi")).await;
        s.expect_count("sheet-food-row-", 1).await;

        s.act(Input::SearchFood("zzz-missing")).await;
        s.expect_count("sheet-food-row-", 0).await;
        let icon = s.bounds("sheet-food-empty-icon").await;
        if s.enforces_desktop_px() {
            assert!((icon.width - 50.0).abs() <= 1.0);
        } else {
            assert!(icon.width > 0.0);
        }
        s.expect_text("sheet-food-empty", "No matches found").await;
    }

    pub(super) async fn heart_and_confirm_food(&mut self) {
        let mut s = SheetSteps::new(self.panel);
        s.open_panel().await;
        s.act(Input::OpenRight).await;
        s.act(Input::SearchFood("Sushi")).await;

        s.act(Input::LikeSushi).await;
        s.expect_present("sheet-panel", true).await;
        s.expect_present("sheet-food-check-43", false).await;
        s.expect_present("sheet-selection-report", false).await;

        s.act(Input::SelectSushi).await;
        s.expect_present("sheet-food-check-43", true).await;
        s.expect_text("sheet-selection-prefix", "You have selected:")
            .await;
        s.expect_text("sheet-selected-food", "Sushi (Japan)").await;
    }

    pub(super) async fn nested_confirm_dialog_and_escape(&mut self) {
        let mut s = SheetSteps::new(self.panel);
        s.open_panel().await;
        s.act(Input::OpenRight).await;
        s.act(Input::TypeName("Ada")).await;

        s.act(Input::TestNotification).await;
        s.expect_text("sheet-notice-1", "Hello this is message from Sheet.")
            .await;

        s.act(Input::OpenConfirmDialog).await;
        s.expect_text("sheet-confirm-message", "Confirm dialog opened from sheet.")
            .await;
        s.expect_present("sheet-confirm-ok", true).await;

        s.act(Input::PressEscape).await;
        s.expect_present("sheet-confirm-modal", false).await;
        s.expect_present("sheet-panel", true).await;
        s.expect_input("sheet-name-input", "Ada").await;
        s.expect_text("sheet-notice-2", "You have pressed cancel.")
            .await;

        s.act(Input::OpenConfirmDialog).await;
        s.act(Input::ConfirmOk).await;
        s.expect_present("sheet-confirm-modal", false).await;
        s.expect_text("sheet-notice-3", "You have pressed ok.")
            .await;
        s.expect_input("sheet-name-input", "Ada").await;

        s.act(Input::CancelSheet).await;
        s.expect_present("sheet-panel", false).await;
        s.expect_focus_restored("sheet-open-right").await;
    }

    pub(super) async fn scrollable_sheet(&mut self) {
        let mut s = SheetSteps::new(self.panel);
        s.open_panel().await;
        s.act(Input::OpenScrollable).await;
        let panel = s.bounds("sheet-panel").await;
        if s.enforces_desktop_px() {
            assert!((panel.width - 350.0).abs() <= 1.0);
        } else {
            assert!(panel.width > 0.0);
        }
        s.expect_text("sheet-title", "Scrollable Sheet").await;
        s.expect_present("sheet-name-input", false).await;
        s.expect_present("sheet-confirm", false).await;
        s.expect_text("sheet-scroll-line-1", "This is a scrollable sheet.")
            .await;
        s.act(Input::ScrollToBottomLine).await;
        s.expect_text("sheet-scroll-line-150", "This is a scrollable sheet.")
            .await;
    }

    pub(super) async fn overlay_backdrop_dismissal(&mut self) {
        let mut s = SheetSteps::new(self.panel);
        s.open_panel().await;
        s.act(Input::OpenOptions).await;
        s.expect_checked("sheet-option-overlay", true).await;
        s.expect_checked("sheet-option-overlay-closable", true)
            .await;
        s.act(Input::OpenRight).await;
        s.act(Input::ClickBackdrop).await;
        s.expect_present("sheet-panel", false).await;
        s.expect_focus_restored("sheet-open-right").await;

        s.act(Input::OpenOptions).await;
        s.act(Input::ToggleOverlayClosable).await;
        s.expect_checked("sheet-option-overlay-closable", false)
            .await;
        s.act(Input::OpenRight).await;
        s.act(Input::ClickBackdrop).await;
        s.expect_present("sheet-panel", true).await;
        s.act(Input::ConfirmSheet).await;
        s.expect_present("sheet-panel", false).await;
    }

    pub(super) async fn focus_back_and_test_action(&mut self) {
        let mut s = SheetSteps::new(self.panel);
        s.open_panel().await;
        s.act(Input::FocusDraftAndType("Draft")).await;
        s.act(Input::OpenRight).await;
        s.act(Input::CancelSheet).await;
        s.expect_present("sheet-panel", false).await;
        s.expect_focus_restored("sheet-focus-input").await;
        s.expect_input("sheet-focus-input", "Draft").await;

        s.act(Input::TestAction).await;
        s.expect_text("sheet-notice-1", "You have clicked the TestAction.")
            .await;
    }

    pub(super) async fn headings_and_descriptions(&mut self) {
        let mut s = SheetSteps::new(self.panel);
        s.open_panel().await;
        s.expect_text(
            "panel-description",
            "Sheet for open a popup in the edge of the window",
        )
        .await;
        s.expect_text("sheet-placement-heading", "Placement").await;
        s.expect_text(
            "sheet-placement-description",
            "Open a sheet from any edge of the window.",
        )
        .await;
        s.expect_text("sheet-scrollable-heading", "Scrollable Sheet")
            .await;
        s.expect_text("sheet-focus-back-heading", "Focus back test")
            .await;
    }
}
