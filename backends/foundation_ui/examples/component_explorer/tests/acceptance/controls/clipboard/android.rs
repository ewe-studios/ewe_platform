//! Run the shared `Clipboard` acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use super::{
    protocol::{Check, CopyControl, Input, LiveClipboardPanel},
    spec::{run_scenario, Scenario},
};
use crate::support::android::AndroidExplorerDriver;

struct AndroidClipboard {
    driver: AndroidExplorerDriver,
}

impl AndroidClipboard {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Clipboard")
            .unwrap_or_else(|error| panic!("Open Clipboard panel on Android: {error}"));
        Self { driver }
    }

    fn ensure_visible(&self, id: &str) {
        let mut node = self
            .driver
            .scroll_to(id)
            .unwrap_or_else(|error| panic!("Scroll to Android {id}: {error}"));
        for _ in 0..3 {
            if node.bounds.top >= 0 && node.bounds.bottom < 2240 {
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
            node.bounds.top >= 0 && node.bounds.bottom < 2240,
            "Android element {id} remained outside viewport: {:?}",
            node.bounds
        );
    }

    fn verify_os_clipboard_paste(&self, expected: &str) {
        self.ensure_visible("clipboard-input");
        let saved = self
            .driver
            .text("clipboard-input")
            .ok()
            .flatten()
            .unwrap_or_default();
        self.driver
            .clear_text("clipboard-input")
            .unwrap_or_else(|error| panic!("Clear Android clipboard-input before paste: {error}"));
        self.driver
            .press_key("KEYCODE_PASTE")
            .unwrap_or_else(|error| panic!("Paste from Android ClipboardManager: {error}"));
        self.driver
            .wait_for_text("clipboard-input", expected)
            .unwrap_or_else(|error| {
                panic!("Verify Android OS clipboard pasted {expected:?}: {error}")
            });
        if saved != expected {
            self.driver
                .type_text("clipboard-input", &saved)
                .unwrap_or_else(|error| panic!("Restore Android clipboard-input: {error}"));
        }
    }
}

impl LiveClipboardPanel for AndroidClipboard {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::EditInput(text) => {
                self.ensure_visible("clipboard-input");
                if text.is_empty() {
                    self.driver
                        .clear_text("clipboard-input")
                        .unwrap_or_else(|error| panic!("Clear Android clipboard-input: {error}"));
                } else {
                    self.driver
                        .type_text("clipboard-input", text)
                        .unwrap_or_else(|error| panic!("Edit Android clipboard-input: {error}"));
                }
            }
            Input::TapCopy(control) | Input::PressEnterCopy(control) => {
                let id = control.id();
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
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
        let _ = self.driver.wait_for_settled();
        ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Title(expected) => {
                self.ensure_visible("panel-title");
                self.driver
                    .wait_for_text("panel-title", expected)
                    .unwrap_or_else(|error| {
                        panic!("Verify Android panel-title == {expected:?}: {error}")
                    });
            }
            Check::Description(expected) => {
                self.ensure_visible("panel-description");
                self.driver
                    .wait_for_text("panel-description", expected)
                    .unwrap_or_else(|error| {
                        panic!("Verify Android panel-description == {expected:?}: {error}")
                    });
            }
            Check::ElementVisible(id) => {
                self.ensure_visible(id);
                assert!(
                    self.driver.is_visible(id).unwrap_or(false),
                    "Expected Android element {id} to be visible"
                );
            }
            Check::TextEquals(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for_text(id, expected)
                    .unwrap_or_else(|error| panic!("Verify Android {id} == {expected:?}: {error}"));
            }
            Check::ConfirmationText(expected) => {
                self.ensure_visible("clipboard-confirmation");
                self.driver
                    .wait_for_text("clipboard-confirmation", expected)
                    .unwrap_or_else(|error| {
                        panic!("Verify Android clipboard-confirmation == {expected:?}: {error}")
                    });
            }
            Check::InputValue(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for_text(id, expected)
                    .unwrap_or_else(|error| panic!("Verify Android {id} == {expected:?}: {error}"));
            }
            Check::NoticeVisible(expected) => {
                if expected {
                    self.ensure_visible("clipboard-notice");
                    assert!(self.driver.is_visible("clipboard-notice").unwrap_or(false));
                } else {
                    let visible = self.driver.is_visible("clipboard-notice").unwrap_or(false);
                    assert!(!visible, "Expected Android clipboard-notice hidden");
                }
            }
            Check::ClipboardText(expected) => {
                self.verify_os_clipboard_paste(expected);
            }
            Check::Icons(_, _) | Check::ClipboardWriteCount(_) | Check::SuffixFitsInRow => {}
        }
        ready(())
    }
}

fn run_android_copy_flow(mode: VisualRenderMode) {
    block_on_future_scoped(async move {
        let mut panel = AndroidClipboard::open(mode);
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

        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after Clipboard scenario");
    });
}

#[valtron_test]
fn clipboard_android_server_rendered_and_on_device() {
    for mode in VisualRenderMode::ALL {
        run_android_copy_flow(mode);
    }
}
