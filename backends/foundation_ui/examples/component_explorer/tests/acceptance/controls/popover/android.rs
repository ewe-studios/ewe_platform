//! Run the shared `Popover` acceptance scenarios on Android in both render modes.

use std::{
    future::{ready, Future},
    thread,
    time::Duration,
};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidUiNode, VisualRenderMode};

use super::{
    live_protocol::{Check, Input, LivePopoverPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::android::AndroidExplorerDriver;

const ANDROID_SCROLL_STEPS: usize = 6;

struct AndroidPopover {
    driver: AndroidExplorerDriver,
}

impl AndroidPopover {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Popover")
            .unwrap_or_else(|error| panic!("Open Popover panel on Android: {error}"));
        Self { driver }
    }

    fn is_in_viewport(node: &AndroidUiNode) -> bool {
        node.is_visible() && node.bounds.top >= 0 && node.bounds.bottom < 2240
    }

    fn scroll_to_top(&self) {
        for _ in 0..ANDROID_SCROLL_STEPS {
            if let Ok(Some(node)) = self.driver.node("panel-title") {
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
                break;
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
            "Android element {id} remained outside viewport bounds: {:?}",
            node.bounds
        );
        node
    }
}

impl LivePopoverPanel for AndroidPopover {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::Tap(id) | Input::SecondaryClick(id) => {
                if matches!(input, Input::SecondaryClick(_)) {
                    let node = self.ensure_visible(id);
                    let (cx, cy) = node.bounds.center();
                    let _ = self.driver.ui().swipe(cx, cy, cx, cy, 800);
                } else {
                    self.ensure_visible(id);
                    self.driver
                        .tap(id)
                        .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
                }
            }
            Input::Type(id, text) => {
                self.ensure_visible(id);
                self.driver
                    .type_text(id, text)
                    .unwrap_or_else(|error| panic!("Type {text:?} into Android {id}: {error}"));
            }
            Input::ToggleArrow => {
                self.ensure_visible("popover-arrow");
                self.driver
                    .tap("popover-arrow")
                    .unwrap_or_else(|error| panic!("Tap Android popover-arrow: {error}"));
            }
            Input::DismissOutside => {
                if let Ok(Some(backdrop)) = self.driver.node("ewe-popover-backdrop") {
                    let (bx, by) = backdrop.bounds.center();
                    let _ = self.driver.ui().tap_point(bx.min(32), by.min(180));
                } else {
                    self.driver
                        .press_back()
                        .unwrap_or_else(|error| panic!("Dismiss Android popover: {error}"));
                }
            }
            Input::DismissEscape => {
                // On Android with an active text field inside a Dialog, initial Back presses
                // dismiss the soft keyboard (IME) and input focus before the Dialog receives Back.
                for attempt in 0..4 {
                    if attempt > 0 {
                        thread::sleep(Duration::from_millis(350));
                    }
                    self.driver.press_back().unwrap_or_else(|error| {
                        panic!(
                            "Press Android Back (attempt {}) to dismiss popover: {error}",
                            attempt + 1
                        )
                    });
                    let _ = self.driver.wait_for_settled();
                    let still_open = self
                        .driver
                        .node("popover-form")
                        .unwrap_or_else(|error| {
                            panic!(
                                "Check popover-form after Android Back attempt {}: {error}",
                                attempt + 1
                            )
                        })
                        .is_some();
                    if !still_open {
                        break;
                    }
                }
            }
            Input::WaitAsyncLoaded => {
                self.driver
                    .wait_for_id("popover-loaded-1")
                    .unwrap_or_else(|error| {
                        panic!("Wait for Android popover-loaded-1 after async delay: {error}")
                    });
            }
            Input::ToggleTheme => {
                self.scroll_to_top();
                self.ensure_visible("mobile-theme-toggle");
                self.driver
                    .tap("mobile-theme-toggle")
                    .unwrap_or_else(|error| panic!("Tap Android mobile-theme-toggle: {error}"));
            }
        }
        if !matches!(input, Input::Tap("popover-submenu")) {
            let _ = self.driver.wait_for_settled();
        }
        ready(())
    }

    #[allow(clippy::too_many_lines)]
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
            Check::Description(expected) => {
                self.scroll_to_top();
                self.ensure_visible("panel-description");
                self.driver
                    .wait_for_text("panel-description", expected)
                    .unwrap_or_else(|error| {
                        panic!("Verify Android panel-description == {expected:?}: {error}")
                    });
            }
            Check::ElementVisible(id) => {
                let node = if id == "popover-loading" {
                    self.driver
                        .wait_for_id(id)
                        .unwrap_or_else(|error| panic!("Expected Android {id} visible: {error}"))
                } else {
                    self.ensure_visible(id)
                };
                assert!(
                    node.is_visible(),
                    "Expected Android element {id} to be visible"
                );
            }
            Check::ElementPresent(id, expected) => {
                if expected {
                    self.driver
                        .wait_for_id(id)
                        .unwrap_or_else(|error| panic!("Expected Android {id} present: {error}"));
                } else {
                    self.driver
                        .wait_for_id_absent(id)
                        .unwrap_or_else(|error| panic!("Expected Android {id} absent: {error}"));
                }
            }
            Check::TextEquals(id, expected) | Check::InputValue(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for_text(id, expected)
                    .unwrap_or_else(|error| panic!("Verify Android {id} == {expected:?}: {error}"));
            }
            Check::TextContains(id, expected) => self.verify_text_contains(id, expected),
            Check::ArrowChecked(expected) => {
                self.ensure_visible("popover-arrow");
                self.driver
                    .wait_for(
                        &format!("Android popover-arrow checked == {expected}"),
                        |hierarchy| {
                            let node = hierarchy.by_id("popover-arrow")?;
                            (node.checked == expected).then_some(())
                        },
                    )
                    .unwrap_or_else(|error| {
                        panic!("Verify Android popover-arrow checked={expected}: {error}")
                    });
            }
            Check::ResultEquals(expected) => {
                self.ensure_visible("popover-result");
                self.driver
                    .wait_for_text("popover-result", expected)
                    .unwrap_or_else(|error| {
                        panic!("Verify Android popover-result == {expected:?}: {error}")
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

impl AndroidPopover {
    fn verify_text_contains(&self, id: &str, expected: &str) {
        self.ensure_visible(id);
        self.driver
            .wait_for(
                &format!("Android {id} contains {expected:?}"),
                |hierarchy| {
                    if hierarchy
                        .by_id(id)
                        .is_some_and(|node| node.effective_text().contains(expected))
                    {
                        return Some(());
                    }
                    hierarchy
                        .nodes
                        .iter()
                        .any(|node| node.effective_text().contains(expected))
                        .then_some(())
                },
            )
            .unwrap_or_else(|error| panic!("Verify Android {id} contains {expected:?}: {error}"));
    }
}

fn run_android_case(mode: VisualRenderMode, scenario: Scenario) {
    block_on_future_scoped(async move {
        let mut panel = AndroidPopover::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after Popover scenario");
    });
}

macro_rules! android_popover_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_cards_and_variants_render() {
                run_android_case($mode, Scenario::AllCardsAndVariants);
            }

            #[valtron_test]
            fn default_and_dismiss_work() {
                run_android_case($mode, Scenario::DefaultAndDismiss);
            }

            #[valtron_test]
            fn form_and_list_work() {
                run_android_case($mode, Scenario::FormAndList);
            }

            #[valtron_test]
            fn context_style_boundary_and_async_work() {
                run_android_case($mode, Scenario::ContextStyleBoundaryAndAsync);
            }

            #[valtron_test]
            fn anchors_and_arrows_work() {
                run_android_case($mode, Scenario::AnchorsAndArrows);
            }

            #[valtron_test]
            fn theme_toggle_switches_appearance_and_restores() {
                run_android_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

android_popover_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_popover_scenarios!(on_device, VisualRenderMode::OnDevice);
