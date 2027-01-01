//! Run the shared `Shell` acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidUiNode, VisualRenderMode};

use super::{
    live_protocol::{Check, Input, LiveShellPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::android::{AndroidExplorerConfig, AndroidExplorerDriver};

const ANDROID_SCROLL_STEPS: usize = 20;

struct AndroidShell {
    driver: AndroidExplorerDriver,
}

impl AndroidShell {
    fn open(mode: VisualRenderMode) -> Self {
        let mut config = AndroidExplorerConfig::from_env();
        config.ui = config.ui.with_max_scroll_steps(24);
        let mut driver = AndroidExplorerDriver::launch_with_config(mode, config)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Shell")
            .unwrap_or_else(|error| panic!("Open Shell panel on Android: {error}"));
        Self { driver }
    }

    fn is_in_viewport(node: &AndroidUiNode) -> bool {
        node.is_visible() && node.bounds.top >= 0 && node.bounds.bottom < 2240
    }

    fn scroll_to_top(&self) {
        for _ in 0..ANDROID_SCROLL_STEPS {
            if let Ok(Some(node)) = self.driver.node("shell-rust-heading") {
                if Self::is_in_viewport(&node) {
                    return;
                }
            }
            let _ = self.driver.scroll_up();
            let _ = self.driver.wait_for_settled();
        }
    }

    fn ensure_visible(&self, id: &str) -> AndroidUiNode {
        if let Ok(Some(node)) = self.driver.node(id) {
            if Self::is_in_viewport(&node) {
                return node;
            }
            if node.is_visible() && node.bounds.top < 0 {
                for _ in 0..ANDROID_SCROLL_STEPS {
                    let _ = self.driver.scroll_up();
                    let _ = self.driver.wait_for_settled();
                    if let Ok(Some(updated)) = self.driver.node(id) {
                        if Self::is_in_viewport(&updated) {
                            return updated;
                        }
                    }
                }
            }
        }
        let mut node = self
            .driver
            .scroll_to(id)
            .unwrap_or_else(|error| panic!("Scroll to Android {id}: {error}"));
        for _ in 0..3 {
            if Self::is_in_viewport(&node) {
                return node;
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
        assert!(
            Self::is_in_viewport(&node),
            "Android element {id} remained outside viewport bounds (0..2240): {:?}",
            node.bounds
        );
        node
    }
}

impl LiveShellPanel for AndroidShell {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Click(id) => {
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::ToggleTheme => {
                self.scroll_to_top();
                self.ensure_visible("mobile-theme-toggle");
                self.driver
                    .tap("mobile-theme-toggle")
                    .unwrap_or_else(|error| panic!("Tap Android mobile-theme-toggle: {error}"));
            }
        }
        let _ = self.driver.wait_for_settled();
        ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Title(expected) => {
                self.scroll_to_top();
                self.ensure_visible("panel-title");
                self.driver
                    .wait_for_text("panel-title", expected)
                    .unwrap_or_else(|error| {
                        panic!("Verify Android panel-title == {expected:?}: {error}")
                    });
            }
            Check::ElementVisible(id) => {
                let node = self.ensure_visible(id);
                assert!(
                    node.is_visible(),
                    "Expected Android element {id} to be visible"
                );
            }
            Check::ElementHiddenOrAbsent(id) => {
                self.driver
                    .wait_for_id_absent(id)
                    .unwrap_or_else(|error| panic!("Expected Android {id} hidden/absent: {error}"));
            }
            Check::TextEquals(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for_text(id, expected)
                    .unwrap_or_else(|error| panic!("Verify Android {id} == {expected:?}: {error}"));
            }
            Check::Enabled(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for(
                        &format!("Android {id} enabled == {expected}"),
                        |hierarchy| {
                            let node = hierarchy.by_id(id)?;
                            (node.enabled == expected).then_some(())
                        },
                    )
                    .unwrap_or_else(|error| {
                        panic!("Verify Android {id} enabled={expected}: {error}")
                    });
            }
            Check::IsDark(expected) => {
                self.scroll_to_top();
                self.ensure_visible("mobile-theme-toggle");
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
        let mut panel = AndroidShell::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after Shell scenario");
    });
}

macro_rules! android_shell_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_sections_and_opening_structure_render() {
                run_android_case($mode, Scenario::AllSectionsAndOpeningStructure);
            }

            #[valtron_test]
            fn watchlist_syncs_across_boards_watch_all_and_clear() {
                run_android_case($mode, Scenario::WatchlistSyncAndBulkActions);
            }

            #[valtron_test]
            fn pause_resume_and_feed_modes_update_state() {
                run_android_case($mode, Scenario::PauseResumeAndFeedModes);
            }

            #[valtron_test]
            fn native_motion_mode_toggle_and_reload_preserve_watches() {
                run_android_case($mode, Scenario::NativeMotionAndReload);
            }

            #[valtron_test]
            fn theme_toggle_switches_appearance_and_restores() {
                run_android_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

android_shell_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_shell_scenarios!(on_device, VisualRenderMode::OnDevice);
