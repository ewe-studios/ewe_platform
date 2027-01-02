//! Run the shared `Rating` acceptance scenarios against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    live_protocol::{Check, Input, LiveRatingPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;
const MAX_VIEWPORT_HEIGHT: f64 = 860.0;

struct IosRating<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosRating<'_> {
    fn is_visible_element(state: &IosElementState) -> bool {
        state.exists
            && (state.hittable || !state.enabled)
            && state.frame.is_some_and(|frame| {
                frame.y >= 0.0
                    && frame.y < MAX_VIEWPORT_HEIGHT
                    && frame.width > 0.0
                    && frame.height > 0.0
            })
    }

    fn is_selected(state: &IosElementState) -> bool {
        state.selected || state.value.as_deref() == Some("Selected")
    }

    async fn scroll_to_top(&mut self) {
        for _ in 0..MAX_SCROLL_STEPS {
            if let Ok(state) = self.driver.read_element("rating-size").await {
                if Self::is_visible_element(&state) {
                    return;
                }
            }
            let _ = self.driver.scroll("down", None).await;
            let _ = self.driver.wait_settled().await;
        }
    }

    async fn scroll_to_element(&mut self, id: &str) -> bool {
        if let Ok(state) = self.driver.read_element(id).await {
            if Self::is_visible_element(&state) {
                return true;
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let direction = match self.driver.read_element(id).await {
                Ok(state) if Self::is_visible_element(&state) => return true,
                Ok(state) if state.exists && state.frame.is_some_and(|frame| frame.y < 0.0) => {
                    "down"
                }
                _ => "up",
            };
            let _ = self.driver.scroll(direction, None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_visible_element(&state) {
                    return true;
                }
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let _ = self.driver.scroll("down", None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_visible_element(&state) {
                    return true;
                }
            }
        }
        false
    }

    async fn wait_for_text(&mut self, id: &str, expected: &str) {
        assert!(
            self.scroll_to_element(id).await,
            "Scroll iOS element {id} into viewport"
        );
        let description = format!("iOS #{id} text == {expected:?}");
        self.driver
            .wait_for_element(id, &description, |state| {
                state.exists
                    && (state.label.trim() == expected
                        || state.value.as_deref().map(str::trim) == Some(expected))
            })
            .await
            .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
    }
}

impl LiveRatingPanel for IosRating<'_> {
    async fn act(&mut self, input: Input) {
        match input {
            Input::Tap(id) => {
                assert!(
                    self.scroll_to_element(id).await,
                    "Scroll iOS element {id} into viewport before tapping"
                );
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
                let _ = self.driver.wait_settled().await;
            }
            Input::TryTapDisabled(id) => {
                assert!(
                    self.scroll_to_element(id).await,
                    "Scroll disabled iOS element {id} into viewport"
                );
                let _ = self.driver.tap(id).await;
                let _ = self.driver.wait_settled().await;
            }
            Input::ToggleTheme => {
                self.scroll_to_top().await;
                self.driver
                    .tap("ewe-appearance-toggle")
                    .await
                    .expect("Tap iOS ewe-appearance-toggle");
                let _ = self.driver.wait_settled().await;
            }
        }
    }

    async fn verify(&mut self, check: Check) {
        match check {
            Check::Visible(id) => {
                assert!(
                    self.scroll_to_element(id).await,
                    "Expected iOS element {id} visible in viewport"
                );
            }
            Check::Absent(id) => {
                let description = format!("iOS #{id} absent");
                self.driver
                    .wait_for_element(id, &description, |state| !state.exists)
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
            Check::Text(id, expected) => {
                self.wait_for_text(id, expected).await;
            }
            Check::Checked(id, expected) => {
                assert!(
                    self.scroll_to_element(id).await,
                    "Scroll iOS element {id} into viewport to verify checked={expected}"
                );
                let description = format!("iOS #{id} checked == {expected}");
                self.driver
                    .wait_for_element(id, &description, |state| {
                        state.exists && Self::is_selected(state) == expected
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
            Check::Disabled(id) => {
                assert!(
                    self.scroll_to_element(id).await,
                    "Scroll iOS element {id} into viewport to verify disabled"
                );
                let description = format!("iOS #{id} disabled");
                self.driver
                    .wait_for_element(id, &description, |state| state.exists && !state.enabled)
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
            Check::ThemeDark(expected) => {
                let description = format!("iOS theme dark == {expected}");
                self.driver
                    .wait_for_element("ewe-appearance-toggle", &description, |state| {
                        state.exists
                            && state.label.to_ascii_lowercase().contains("light") == expected
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
        }
    }
}

fn run_ios_case(mode: VisualRenderMode, scenario: Scenario) {
    block_on_future_scoped(async move {
        let mut driver = IosExplorerDriver::start(mode)
            .await
            .unwrap_or_else(|error| panic!("Start iOS Explorer ({mode:?}): {error}"));
        driver
            .open_panel("Rating")
            .await
            .expect("Open Rating panel on iOS");
        let mut panel = IosRating {
            driver: &mut driver,
        };
        run_scenario(&mut panel, scenario).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! ios_rating_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn initial_sections_and_scores_render() {
                run_ios_case($mode, Scenario::InitialSectionsAndScoresRender);
            }

            #[valtron_test]
            fn selecting_default_star_updates_default_and_color() {
                run_ios_case($mode, Scenario::SelectingDefaultStarUpdatesDefaultAndColor);
            }

            #[valtron_test]
            fn selecting_filled_star_lowers_rating() {
                run_ios_case($mode, Scenario::SelectingFilledStarLowersRating);
            }

            #[valtron_test]
            fn selecting_color_star_updates_only_color() {
                run_ios_case($mode, Scenario::SelectingColorStarUpdatesOnlyColor);
            }

            #[valtron_test]
            fn disabled_rating_rejects_selection() {
                run_ios_case($mode, Scenario::DisabledRatingRejectsSelection);
            }

            #[valtron_test]
            fn size_menu_switches_size_and_keeps_scores() {
                run_ios_case($mode, Scenario::SizeMenuSwitchesSizeAndKeepsScores);
            }

            #[valtron_test]
            fn theme_toggle_preserves_rating_sections() {
                run_ios_case($mode, Scenario::ThemeTogglePreservesRatingSections);
            }
        }
    };
}

ios_rating_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
ios_rating_scenarios!(on_device, VisualRenderMode::OnDevice);
