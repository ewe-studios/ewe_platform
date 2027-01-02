//! Run the shared `LiveRegion` acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidUiNode, VisualRenderMode};

use super::{
    live_protocol::{Check, Input, LiveLiveRegionPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::android::AndroidExplorerDriver;

const ANDROID_SCROLL_STEPS: usize = 8;

struct AndroidLiveRegion {
    driver: AndroidExplorerDriver,
}

impl AndroidLiveRegion {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("LiveRegion")
            .unwrap_or_else(|error| panic!("Open LiveRegion panel on Android: {error}"));
        Self { driver }
    }

    fn is_in_viewport(node: &AndroidUiNode) -> bool {
        node.is_visible() && node.bounds.top >= 0 && node.bounds.bottom < 2240
    }

    fn scroll_to_top(&self) {
        for _ in 0..ANDROID_SCROLL_STEPS {
            if let Ok(Some(node)) = self.driver.node("live-region-polite-heading") {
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
}

impl LiveLiveRegionPanel for AndroidLiveRegion {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Click(id) => {
                let node = self.ensure_visible(id);
                let (cx, cy) = node.bounds.center();
                self.driver
                    .ui()
                    .tap_point(cx, cy)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
                let _ = self.driver.wait_for_settled();
            }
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
            Check::Text(id, expected) => {
                if expected.is_empty() {
                    self.driver
                        .wait_for(&format!("Android {id} text empty"), |hierarchy| {
                            let text = hierarchy
                                .by_id(id)
                                .map_or_default(AndroidUiNode::effective_text);
                            text.trim().is_empty().then_some(())
                        })
                        .unwrap_or_else(|error| {
                            panic!("Expected Android {id} text empty: {error}")
                        });
                } else {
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
        let mut panel = AndroidLiveRegion::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after LiveRegion scenario");
    });
}

macro_rules! android_live_region_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn initial_polite_and_assertive_sections_render() {
                run_android_case($mode, Scenario::InitialPoliteAndAssertiveSectionsRender);
            }

            #[valtron_test]
            fn polite_save_increments_announcement_count() {
                run_android_case($mode, Scenario::PoliteSaveIncrementsAnnouncementCount);
            }

            #[valtron_test]
            fn assertive_failure_announces_and_clears_silently_on_save() {
                run_android_case(
                    $mode,
                    Scenario::AssertiveFailureAnnouncesAndClearsSilentlyOnSave,
                );
            }

            #[valtron_test]
            fn theme_toggle_preserves_live_regions() {
                run_android_case($mode, Scenario::ThemeTogglePreservesLiveRegions);
            }
        }
    };
}

android_live_region_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_live_region_scenarios!(on_device, VisualRenderMode::OnDevice);
