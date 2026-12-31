//! Run the shared `Clipboard` acceptance scenarios against the live iOS Simulator.

use std::{env, process::Command};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    protocol::{Check, CopyControl, Input, LiveClipboardPanel},
    spec::{run_scenario, Scenario},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;
const MAX_VIEWPORT_HEIGHT: f64 = 860.0;
const DEFAULT_IOS_UDID: &str = "3EB9B00E-CB1F-43CE-9112-87F089994590";

struct IosClipboard<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosClipboard<'_> {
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

    fn read_simulator_pasteboard() -> String {
        let udid = env::var("EWE_IOS_UDID").unwrap_or_else(|_| DEFAULT_IOS_UDID.to_owned());
        let output = Command::new("xcrun")
            .args(["simctl", "pbpaste", &udid])
            .output()
            .expect("Read iOS Simulator pasteboard via xcrun simctl pbpaste");
        assert!(
            output.status.success(),
            "xcrun simctl pbpaste failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }
}

impl LiveClipboardPanel for IosClipboard<'_> {
    async fn act(&mut self, input: Input) {
        match input {
            Input::EditInput(text) => {
                assert!(
                    self.scroll_to_element("clipboard-input", true).await,
                    "Locate hittable iOS clipboard-input"
                );
                if text.is_empty() {
                    self.driver
                        .clear_text("clipboard-input")
                        .await
                        .unwrap_or_else(|error| panic!("Clear iOS clipboard-input: {error}"));
                } else {
                    self.driver
                        .type_text("clipboard-input", text)
                        .await
                        .unwrap_or_else(|error| panic!("Edit iOS clipboard-input: {error}"));
                }
            }
            Input::TapCopy(control) | Input::PressEnterCopy(control) => {
                let id = control.id();
                assert!(
                    self.scroll_to_element(id, true).await,
                    "Locate hittable iOS {id}"
                );
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
            }
            Input::SeedClipboard(_)
            | Input::AdvanceMs(_)
            | Input::NarrowViewport
            | Input::DefaultViewport
            | Input::OpenPreview
            | Input::EditPreview(_)
            | Input::TapPreviewReset
            | Input::TriggerRejectedCopy => {}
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
            Check::TextEquals(id, expected) => self.wait_for_text(id, expected).await,
            Check::ConfirmationText(expected) => {
                self.wait_for_text("clipboard-confirmation", expected).await;
            }
            Check::InputValue(id, expected) => self.wait_for_text(id, expected).await,
            Check::NoticeVisible(expected) => {
                if expected {
                    let visible = self.scroll_to_element("clipboard-notice", false).await;
                    assert!(visible, "Expected iOS clipboard-notice visible");
                } else {
                    let visible = self
                        .driver
                        .read_element("clipboard-notice")
                        .await
                        .is_ok_and(|state| state.exists && state.hittable);
                    assert!(!visible, "Expected iOS clipboard-notice hidden");
                }
            }
            Check::ClipboardText(expected) => {
                let actual = Self::read_simulator_pasteboard();
                assert_eq!(actual, expected, "Expected iOS UIPasteboard text");
            }
            Check::Icons(_, _) | Check::ClipboardWriteCount(_) | Check::SuffixFitsInRow => {}
        }
    }
}

fn run_ios_copy_flow(mode: VisualRenderMode) {
    block_on_future_scoped(async move {
        let mut driver = IosExplorerDriver::start(mode)
            .await
            .unwrap_or_else(|error| panic!("Start iOS Explorer ({mode:?}): {error}"));
        driver
            .open_panel("Clipboard")
            .await
            .expect("Open Clipboard panel on iOS");
        let mut panel = IosClipboard {
            driver: &mut driver,
        };
        run_scenario(&mut panel, Scenario::AllCardsAndVariants).await;
        panel.act(Input::TapCopy(CopyControl::Default)).await;
        panel.verify(Check::NoticeVisible(true)).await;
        panel
            .verify(Check::ConfirmationText("Copied value: masked :false"))
            .await;
        panel.verify(Check::ClipboardText("masked :false")).await;

        panel.act(Input::EditInput("Résumé 42")).await;
        panel.act(Input::TapCopy(CopyControl::Suffix)).await;
        panel
            .verify(Check::ConfirmationText("Copied value: Résumé 42"))
            .await;
        panel.verify(Check::ClipboardText("Résumé 42")).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

#[valtron_test]
fn clipboard_ios_server_rendered_and_on_device() {
    for mode in VisualRenderMode::ALL {
        run_ios_copy_flow(mode);
    }
}
