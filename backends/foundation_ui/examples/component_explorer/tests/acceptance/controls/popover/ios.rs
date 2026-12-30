//! Run the shared `Popover` acceptance scenarios against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    live_protocol::{Check, Input, LivePopoverPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;
const MAX_VIEWPORT_HEIGHT: f64 = 860.0;

struct IosPopover<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosPopover<'_> {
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

    fn is_tappable_element(state: &IosElementState) -> bool {
        state.exists
            && state.hittable
            && state.frame.is_some_and(|frame| {
                frame.y >= 0.0
                    && frame.y < MAX_VIEWPORT_HEIGHT
                    && frame.width > 0.0
                    && frame.height > 0.0
            })
    }

    async fn scroll_to_element(&mut self, id: &str, require_hittable: bool) -> bool {
        let ready = if require_hittable {
            Self::is_tappable_element
        } else {
            Self::is_visible_element
        };
        if let Ok(state) = self.driver.read_element(id).await {
            if ready(&state) {
                return true;
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let direction = match self.driver.read_element(id).await {
                Ok(state) if ready(&state) => return true,
                Ok(state) if state.exists && state.frame.is_some_and(|frame| frame.y < 0.0) => {
                    "down"
                }
                _ => "up",
            };
            let _ = self.driver.scroll(direction, None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if ready(&state) {
                    return true;
                }
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let _ = self.driver.scroll("down", None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if ready(&state) {
                    return true;
                }
            }
        }
        false
    }

    async fn wait_for_text(&mut self, id: &str, expected: &str) {
        let _ = self.scroll_to_element(id, false).await;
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

impl LivePopoverPanel for IosPopover<'_> {
    async fn act(&mut self, input: Input) {
        match input {
            Input::Observe => {}
            Input::Tap(id) | Input::SecondaryClick(id) => {
                assert!(
                    self.scroll_to_element(id, true).await,
                    "Locate hittable iOS {id}"
                );
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
            }
            Input::Type(id, text) => {
                assert!(
                    self.scroll_to_element(id, true).await,
                    "Locate hittable iOS {id}"
                );
                self.driver
                    .type_text(id, text)
                    .await
                    .unwrap_or_else(|error| panic!("Type {text:?} into iOS {id}: {error}"));
            }
            Input::ToggleArrow => {
                assert!(
                    self.scroll_to_element("popover-arrow", true).await,
                    "Locate hittable iOS popover-arrow"
                );
                self.driver
                    .tap("popover-arrow")
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS popover-arrow: {error}"));
            }
            Input::DismissOutside => {
                if self
                    .driver
                    .read_element("ewe-popover-backdrop")
                    .await
                    .is_ok_and(|s| s.exists)
                {
                    self.driver
                        .tap("ewe-popover-backdrop")
                        .await
                        .unwrap_or_else(|error| panic!("Tap iOS ewe-popover-backdrop: {error}"));
                } else {
                    let _ = self.driver.press_key("escape").await;
                }
            }
            Input::DismissEscape => {
                let _ = self.driver.press_key("escape").await;
                if self
                    .driver
                    .read_element("popover-form")
                    .await
                    .is_ok_and(|s| s.exists)
                    && self
                        .driver
                        .read_element("ewe-popover-backdrop")
                        .await
                        .is_ok_and(|s| s.exists)
                {
                    let _ = self.driver.tap("ewe-popover-backdrop").await;
                }
            }
            Input::WaitAsyncLoaded => {
                self.driver
                    .wait_for_element("popover-loaded-1", "iOS popover-loaded-1", |state| {
                        state.exists
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected iOS async submenu loaded: {error}"));
            }
            Input::ToggleTheme => {
                assert!(
                    self.scroll_to_element("ewe-appearance-toggle", true).await,
                    "Locate hittable iOS ewe-appearance-toggle"
                );
                self.driver
                    .tap("ewe-appearance-toggle")
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS ewe-appearance-toggle: {error}"));
            }
        }
        let _ = self.driver.wait_settled().await;
    }

    async fn verify(&mut self, check: Check) {
        match check {
            Check::Title(expected) => self.wait_for_text("panel-title", expected).await,
            Check::Description(expected) => {
                self.wait_for_text("panel-description", expected).await;
            }
            Check::ElementVisible(id) => {
                let visible = self.scroll_to_element(id, false).await;
                assert!(visible, "Expected iOS element {id} to be visible");
            }
            Check::ElementPresent(id, expected) => {
                if expected {
                    let _ = self.scroll_to_element(id, false).await;
                    self.driver
                        .wait_for_element(id, &format!("iOS #{id} present"), |state| state.exists)
                        .await
                        .unwrap_or_else(|error| panic!("Expected iOS {id} present: {error}"));
                } else {
                    self.driver
                        .wait_for_element(id, &format!("iOS #{id} absent"), |state| !state.exists)
                        .await
                        .unwrap_or_else(|error| panic!("Expected iOS {id} absent: {error}"));
                }
            }
            Check::TextEquals(id, expected) => self.wait_for_text(id, expected).await,
            Check::TextContains(id, expected) => {
                let _ = self.scroll_to_element(id, false).await;
                let description = format!("iOS #{id} contains {expected:?}");
                self.driver
                    .wait_for_element(id, &description, |state| {
                        state.exists
                            && (state.label.contains(expected)
                                || state
                                    .value
                                    .as_deref()
                                    .is_some_and(|val| val.contains(expected)))
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
            Check::InputValue(id, expected) => {
                let _ = self.scroll_to_element(id, false).await;
                let description = format!("iOS #{id} value == {expected:?}");
                self.driver
                    .wait_for_element(id, &description, |state| {
                        state.exists
                            && (state.value.as_deref().map(str::trim) == Some(expected)
                                || state.label.trim() == expected)
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
            Check::ArrowChecked(expected) => {
                let _ = self.scroll_to_element("popover-arrow", false).await;
                let description = format!("iOS #popover-arrow checked == {expected}");
                self.driver
                    .wait_for_element("popover-arrow", &description, |state| {
                        let checked = state.selected
                            || state.value.as_deref() == Some("1")
                            || state.value.as_deref() == Some("Checked")
                            || state.value.as_deref() == Some("true");
                        state.exists && checked == expected
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
            Check::ResultEquals(expected) => self.wait_for_text("popover-result", expected).await,
            Check::IsDark(expected) => {
                let _ = self.scroll_to_element("ewe-appearance-toggle", false).await;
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
            .open_panel("Popover")
            .await
            .expect("Open Popover panel on iOS");
        let mut panel = IosPopover {
            driver: &mut driver,
        };
        run_scenario(&mut panel, scenario).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! ios_popover_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_cards_and_variants_render() {
                run_ios_case($mode, Scenario::AllCardsAndVariants);
            }

            #[valtron_test]
            fn default_and_dismiss_work() {
                run_ios_case($mode, Scenario::DefaultAndDismiss);
            }

            #[valtron_test]
            fn form_and_list_work() {
                run_ios_case($mode, Scenario::FormAndList);
            }

            #[valtron_test]
            fn context_style_boundary_and_async_work() {
                run_ios_case($mode, Scenario::ContextStyleBoundaryAndAsync);
            }

            #[valtron_test]
            fn anchors_and_arrows_work() {
                run_ios_case($mode, Scenario::AnchorsAndArrows);
            }

            #[valtron_test]
            fn theme_toggle_switches_appearance_and_restores() {
                run_ios_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

ios_popover_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
ios_popover_scenarios!(on_device, VisualRenderMode::OnDevice);
