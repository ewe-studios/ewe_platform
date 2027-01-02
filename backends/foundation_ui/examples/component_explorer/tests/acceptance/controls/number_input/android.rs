//! Run the shared `NumberInput` acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidUiNode, VisualRenderMode};

use super::{
    live_protocol::{Check, Input, LiveNumberInputPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::android::AndroidExplorerDriver;

const ANDROID_SCROLL_STEPS: usize = 8;

fn placeholder_for(id: &str) -> Option<&'static str> {
    match id {
        "number-input-default" => Some("Normal Integer"),
        "number-input-disabled" => Some("Disabled"),
        "number-input-suffix" => Some("Unsized Integer"),
        "number-input-range" => Some("Range"),
        "number-input-format" => Some("Mask pattern"),
        "number-input-custom" => Some("Styling"),
        _ => None,
    }
}

struct AndroidNumberInput {
    driver: AndroidExplorerDriver,
}

impl AndroidNumberInput {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("NumberInput")
            .unwrap_or_else(|error| panic!("Open NumberInput panel on Android: {error}"));
        Self { driver }
    }

    fn is_in_viewport(node: &AndroidUiNode) -> bool {
        node.is_visible() && node.bounds.top >= 0 && node.bounds.bottom < 2240
    }

    fn is_visible_in_viewport(node: &AndroidUiNode) -> bool {
        node.is_visible() && node.bounds.bottom > 0 && node.bounds.top < 2240
    }

    fn scroll_to_top(&self) {
        for _ in 0..ANDROID_SCROLL_STEPS {
            if let Some(node) = self
                .driver
                .node("number-input-default-heading")
                .unwrap_or_else(|error| {
                    panic!("Read Android number-input-default-heading: {error}")
                })
            {
                if Self::is_in_viewport(&node) {
                    return;
                }
            }
            self.driver
                .scroll_up()
                .unwrap_or_else(|error| panic!("Scroll Android NumberInput up: {error}"));
            self.driver
                .wait_for_settled()
                .unwrap_or_else(|error| panic!("Wait for Android NumberInput settle: {error}"));
        }
    }

    fn find_in_viewport(&self, id: &str, require_full: bool) -> Option<AndroidUiNode> {
        let matches = |node: &AndroidUiNode| {
            if require_full {
                Self::is_in_viewport(node)
            } else {
                Self::is_visible_in_viewport(node)
            }
        };
        if let Some(node) = self
            .driver
            .node(id)
            .unwrap_or_else(|error| panic!("Read Android {id}: {error}"))
        {
            if matches(&node) {
                return Some(node);
            }
            if node.is_visible() && node.bounds.top < 0 {
                for _ in 0..ANDROID_SCROLL_STEPS {
                    self.driver
                        .scroll_up()
                        .unwrap_or_else(|error| panic!("Scroll Android up for {id}: {error}"));
                    self.driver
                        .wait_for_settled()
                        .unwrap_or_else(|error| panic!("Wait for Android {id} settle: {error}"));
                    if let Some(updated) = self
                        .driver
                        .node(id)
                        .unwrap_or_else(|error| panic!("Read Android {id}: {error}"))
                    {
                        if matches(&updated) {
                            return Some(updated);
                        }
                    }
                }
            }
        }
        let mut node = if let Ok(node) = self.driver.scroll_to(id) {
            node
        } else {
            self.scroll_to_top();
            self.driver
                .scroll_to(id)
                .unwrap_or_else(|error| panic!("Scroll Android {id} into view: {error}"))
        };
        for _ in 0..4 {
            if matches(&node) {
                return Some(node);
            }
            let dy = if node.bounds.top < 0 {
                -((340 - node.bounds.top).clamp(160, 800))
            } else {
                (node.bounds.top - 340).clamp(160, 800)
            };
            self.driver
                .ui()
                .swipe(540, 1400, 540, 1400 - dy, 650)
                .unwrap_or_else(|error| panic!("Adjust Android viewport for {id}: {error}"));
            self.driver
                .wait_for_settled()
                .unwrap_or_else(|error| panic!("Wait for Android {id} settle: {error}"));
            if let Some(updated) = self
                .driver
                .node(id)
                .unwrap_or_else(|error| panic!("Read Android {id}: {error}"))
            {
                if updated.is_visible() {
                    node = updated;
                }
            }
        }
        matches(&node).then_some(node)
    }

    fn ensure_visible(&self, id: &str) -> AndroidUiNode {
        self.find_in_viewport(id, false).unwrap_or_else(|| {
            panic!("Android element {id} could not be scrolled into viewport [0, 2240)")
        })
    }

    fn ensure_tappable(&self, id: &str) -> AndroidUiNode {
        self.find_in_viewport(id, true).unwrap_or_else(|| {
            panic!("Android element {id} could not be scrolled into tappable viewport [0, 2240)")
        })
    }
}

impl LiveNumberInputPanel for AndroidNumberInput {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Click(id) => {
                let node = self.ensure_tappable(id);
                let (cx, cy) = node.bounds.center();
                self.driver
                    .ui()
                    .tap_point(cx, cy)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
                self.driver
                    .wait_for_settled()
                    .unwrap_or_else(|error| panic!("Wait for Android settle after {id}: {error}"));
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
                self.driver.wait_for_settled().unwrap_or_else(|error| {
                    panic!("Wait for Android theme toggle settle: {error}")
                });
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
            Check::FieldValue(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for(
                        &format!("Android {id} value == {expected:?}"),
                        |hierarchy| {
                            let actual = hierarchy.by_id(id)?.effective_text().trim();
                            if expected.is_empty() {
                                return (actual.is_empty() || placeholder_for(id) == Some(actual))
                                    .then_some(());
                            }
                            (actual == expected).then_some(())
                        },
                    )
                    .unwrap_or_else(|error| {
                        panic!("Expected Android {id} value {expected:?}: {error}")
                    });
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
                        panic!("Expected Android {id} enabled={expected}: {error}")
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
        let mut panel = AndroidNumberInput::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after NumberInput scenario");
    });
}

macro_rules! android_number_input_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn initial_gallery_sections_render() {
                run_android_case($mode, Scenario::InitialGallerySectionsRender);
            }

            #[valtron_test]
            fn step_default_and_disabled_guard() {
                run_android_case($mode, Scenario::StepDefaultAndDisabledGuard);
            }

            #[valtron_test]
            fn suffix_info_help_and_bounds() {
                run_android_case($mode, Scenario::SuffixInfoHelpAndBounds);
            }

            #[valtron_test]
            fn range_formatted_and_custom_steps() {
                run_android_case($mode, Scenario::RangeFormattedAndCustomSteps);
            }

            #[valtron_test]
            fn theme_toggle_preserves_number_inputs() {
                run_android_case($mode, Scenario::ThemeTogglePreservesNumberInputs);
            }
        }
    };
}

android_number_input_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_number_input_scenarios!(on_device, VisualRenderMode::OnDevice);
