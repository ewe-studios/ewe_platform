//! Run the shared `Rating` acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidUiNode, VisualRenderMode};

use super::{
    live_protocol::{Check, Input, LiveRatingPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::android::AndroidExplorerDriver;

const ANDROID_SCROLL_STEPS: usize = 8;

struct AndroidRating {
    driver: AndroidExplorerDriver,
}

impl AndroidRating {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Rating")
            .unwrap_or_else(|error| panic!("Open Rating panel on Android: {error}"));
        Self { driver }
    }

    fn is_in_viewport(node: &AndroidUiNode) -> bool {
        node.is_visible() && node.bounds.top >= 0 && node.bounds.bottom < 2240
    }

    fn scroll_to_top(&self) {
        for _ in 0..ANDROID_SCROLL_STEPS {
            if let Ok(Some(node)) = self.driver.node("rating-size") {
                if Self::is_in_viewport(&node) {
                    return;
                }
            }
            let _ = self.driver.scroll_up();
            let _ = self.driver.wait_for_settled();
        }
    }

    fn find_in_viewport(&self, id: &str) -> Option<AndroidUiNode> {
        if let Ok(Some(node)) = self.driver.node(id) {
            if Self::is_in_viewport(&node) {
                return Some(node);
            }
            if node.is_visible() && node.bounds.top < 0 {
                for _ in 0..ANDROID_SCROLL_STEPS {
                    let _ = self.driver.scroll_up();
                    let _ = self.driver.wait_for_settled();
                    if let Ok(Some(updated)) = self.driver.node(id) {
                        if Self::is_in_viewport(&updated) {
                            return Some(updated);
                        }
                    }
                }
            }
        }
        let mut node = self.driver.scroll_to(id).ok()?;
        for _ in 0..4 {
            if Self::is_in_viewport(&node) {
                return Some(node);
            }
            let dy = if node.bounds.top < 0 {
                -((340 - node.bounds.top).clamp(160, 800))
            } else {
                (node.bounds.top - 340).clamp(160, 800)
            };
            let _ = self.driver.ui().swipe(540, 1400, 540, 1400 - dy, 650);
            let _ = self.driver.wait_for_settled();
            if let Ok(Some(updated)) = self.driver.node(id) {
                if updated.is_visible() {
                    node = updated;
                }
            }
        }
        Self::is_in_viewport(&node).then_some(node)
    }

    fn ensure_visible(&self, id: &str) -> AndroidUiNode {
        self.find_in_viewport(id).unwrap_or_else(|| {
            panic!("Android element {id} could not be scrolled into viewport [0, 2240)")
        })
    }

    fn tap_id(&self, id: &str) {
        let node = self.ensure_visible(id);
        let (cx, cy) = node.bounds.center();
        self.driver
            .ui()
            .tap_point(cx, cy)
            .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
        let _ = self.driver.wait_for_settled();
    }
}

impl LiveRatingPanel for AndroidRating {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Tap(id) | Input::TryTapDisabled(id) => self.tap_id(id),
            Input::ToggleTheme => {
                self.scroll_to_top();
                let toggle = self
                    .driver
                    .wait_for_id("mobile-theme-toggle")
                    .expect("Locate mobile-theme-toggle");
                let (cx, cy) = toggle.bounds.center();
                self.driver
                    .ui()
                    .tap_point(cx, cy)
                    .expect("Tap Android mobile-theme-toggle");
                let _ = self.driver.wait_for_settled();
            }
        }
        ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Visible(id) => {
                self.ensure_visible(id);
            }
            Check::Absent(id) => {
                self.driver
                    .wait_for_id_absent(id)
                    .unwrap_or_else(|error| panic!("Expected Android {id} absent: {error}"));
            }
            Check::Text(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for(&format!("Android {id} text == {expected:?}"), |hierarchy| {
                        let text = hierarchy.by_id(id)?.effective_text();
                        (text.trim() == expected).then_some(())
                    })
                    .unwrap_or_else(|error| {
                        panic!("Expected Android {id} text {expected:?}: {error}")
                    });
            }
            Check::Checked(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for(
                        &format!("Android {id} checked == {expected}"),
                        |hierarchy| {
                            let node = hierarchy.by_id(id)?;
                            (node.checked == expected).then_some(())
                        },
                    )
                    .unwrap_or_else(|error| {
                        panic!("Expected Android {id} checked={expected}: {error}")
                    });
            }
            Check::Disabled(id) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for(&format!("Android {id} disabled"), |hierarchy| {
                        let node = hierarchy.by_id(id)?;
                        node.is_disabled().then_some(())
                    })
                    .unwrap_or_else(|error| panic!("Expected Android {id} disabled: {error}"));
            }
            Check::ThemeDark(expected) => {
                self.driver
                    .wait_for(&format!("Android theme dark == {expected}"), |hierarchy| {
                        let label = hierarchy.by_id("mobile-theme-toggle")?.effective_text();
                        let dark = label.trim() == "Light";
                        (dark == expected).then_some(())
                    })
                    .unwrap_or_else(|error| panic!("Verify Android dark={expected}: {error}"));
            }
        }
        ready(())
    }
}

fn run_android_case(mode: VisualRenderMode, scenario: Scenario) {
    block_on_future_scoped(async move {
        let mut panel = AndroidRating::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after Rating scenario");
    });
}

macro_rules! android_rating_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn initial_sections_and_scores_render() {
                run_android_case($mode, Scenario::InitialSectionsAndScoresRender);
            }

            #[valtron_test]
            fn selecting_default_star_updates_default_and_color() {
                run_android_case($mode, Scenario::SelectingDefaultStarUpdatesDefaultAndColor);
            }

            #[valtron_test]
            fn selecting_filled_star_lowers_rating() {
                run_android_case($mode, Scenario::SelectingFilledStarLowersRating);
            }

            #[valtron_test]
            fn selecting_color_star_updates_only_color() {
                run_android_case($mode, Scenario::SelectingColorStarUpdatesOnlyColor);
            }

            #[valtron_test]
            fn disabled_rating_rejects_selection() {
                run_android_case($mode, Scenario::DisabledRatingRejectsSelection);
            }

            #[valtron_test]
            fn size_menu_switches_size_and_keeps_scores() {
                run_android_case($mode, Scenario::SizeMenuSwitchesSizeAndKeepsScores);
            }

            #[valtron_test]
            fn theme_toggle_preserves_rating_sections() {
                run_android_case($mode, Scenario::ThemeTogglePreservesRatingSections);
            }
        }
    };
}

android_rating_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_rating_scenarios!(on_device, VisualRenderMode::OnDevice);
