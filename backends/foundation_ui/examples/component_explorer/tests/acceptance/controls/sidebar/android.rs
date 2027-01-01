//! Run the shared `Sidebar` mobile acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidUiNode, VisualRenderMode};

use super::{
    live_protocol::{Check, Input, LiveSidebarPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::android::AndroidExplorerDriver;

const ANDROID_SCROLL_STEPS: usize = 8;

struct AndroidSidebar {
    driver: AndroidExplorerDriver,
}

impl AndroidSidebar {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Sidebar")
            .unwrap_or_else(|error| panic!("Open Sidebar panel on Android: {error}"));
        Self { driver }
    }

    fn is_in_viewport(node: &AndroidUiNode) -> bool {
        node.is_visible() && node.bounds.top >= 0 && node.bounds.bottom < 2240
    }

    fn scroll_to_top(&self) {
        for _ in 0..ANDROID_SCROLL_STEPS {
            if let Ok(Some(node)) = self.driver.node("sidebar-toggle") {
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

impl LiveSidebarPanel for AndroidSidebar {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Tap(id) => {
                let node = self.ensure_visible(id);
                let (cx, cy) = node.bounds.center();
                self.driver
                    .ui()
                    .tap_point(cx, cy)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
                let _ = self.driver.wait_for_settled();
            }
            Input::TapBackdrop => {
                let backdrop = self
                    .driver
                    .wait_for_id("ewe-modal-backdrop")
                    .expect("Locate Android modal backdrop");
                let tap_x = backdrop.bounds.right - 24;
                let tap_y = backdrop.bounds.center().1;
                self.driver
                    .ui()
                    .tap_point(tap_x, tap_y)
                    .expect("Tap Android Sidebar backdrop scrim");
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
                if id == "sidebar-sample-drawer" {
                    let node = self
                        .driver
                        .wait_for_id(id)
                        .unwrap_or_else(|error| panic!("Expected Android {id} visible: {error}"));
                    assert!(
                        node.is_visible() && node.bounds.top >= 0 && node.bounds.bottom <= 2400,
                        "Expected Android drawer {id} visible in screen bounds, got {:?}",
                        node.bounds
                    );
                } else {
                    self.ensure_visible(id);
                }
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
        let mut panel = AndroidSidebar::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after Sidebar scenario");
    });
}

macro_rules! android_sidebar_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn floating_drawer_opens_by_default_over_page() {
                run_android_case($mode, Scenario::FloatingDrawerOpensByDefaultOverPage);
            }

            #[valtron_test]
            fn backdrop_dismiss_and_hamburger_reopen() {
                run_android_case($mode, Scenario::BackdropDismissAndHamburgerReopen);
            }

            #[valtron_test]
            fn route_selection_updates_page_and_closes_drawer() {
                run_android_case($mode, Scenario::RouteSelectionUpdatesPageAndClosesDrawer);
            }

            #[valtron_test]
            fn options_right_side_moves_floating_drawer() {
                run_android_case($mode, Scenario::OptionsRightSideMovesFloatingDrawer);
            }

            #[valtron_test]
            fn theme_toggle_preserves_sidebar() {
                run_android_case($mode, Scenario::ThemeTogglePreservesSidebar);
            }
        }
    };
}

android_sidebar_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_sidebar_scenarios!(on_device, VisualRenderMode::OnDevice);
