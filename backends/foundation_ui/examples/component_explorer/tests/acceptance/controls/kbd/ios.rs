//! Run the shared `Kbd` acceptance scenarios against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    live_protocol::{Check, Input, LiveKbdPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;
const MAX_VIEWPORT_HEIGHT: f64 = 860.0;

struct IosKbd<'a> {
    driver: &'a mut IosExplorerDriver,
    mode: VisualRenderMode,
}

impl IosKbd<'_> {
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

    async fn scroll_to_top(&mut self) {
        for _ in 0..MAX_SCROLL_STEPS {
            if let Ok(state) = self.driver.read_element("kbd-default-title").await {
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

impl LiveKbdPanel for IosKbd<'_> {
    async fn act(&mut self, input: Input) {
        match input {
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
            Check::Text(id, expected) => {
                self.wait_for_text(id, expected).await;
            }
            Check::KeycapText(id, apple, other) => {
                let expected = match self.mode {
                    VisualRenderMode::ServerRendered if cfg!(target_os = "macos") => apple,
                    _ => other,
                };
                self.wait_for_text(id, expected).await;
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
            .open_panel("Kbd")
            .await
            .expect("Open Kbd panel on iOS");
        let mut panel = IosKbd {
            driver: &mut driver,
            mode,
        };
        run_scenario(&mut panel, scenario).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! ios_kbd_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn default_shortcuts_section_renders() {
                run_ios_case($mode, Scenario::DefaultShortcutsSection);
            }

            #[valtron_test]
            fn outlined_shortcuts_section_renders() {
                run_ios_case($mode, Scenario::OutlinedShortcutsSection);
            }

            #[valtron_test]
            fn literal_labels_section_renders() {
                run_ios_case($mode, Scenario::LiteralLabelsSection);
            }

            #[valtron_test]
            fn theme_toggle_preserves_gallery() {
                run_ios_case($mode, Scenario::ThemeTogglePreservesGallery);
            }
        }
    };
}

ios_kbd_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
ios_kbd_scenarios!(on_device, VisualRenderMode::OnDevice);
