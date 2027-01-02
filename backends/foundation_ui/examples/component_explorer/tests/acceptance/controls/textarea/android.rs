//! Run the shared `Textarea` acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidUiNode, VisualRenderMode};

use super::{
    live_protocol::{Check, Input, LiveTextareaPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::android::{AndroidExplorerConfig, AndroidExplorerDriver};

const ANDROID_SCROLL_STEPS: usize = 24;

fn placeholder_for(id: &str) -> Option<&'static str> {
    match id {
        "textarea-notes" | "textarea-auto-grow" | "textarea-auto-grow-no-wrap" => {
            Some("Enter text here...")
        }
        "textarea-chat" => Some("Type a message, Enter to send, Shift+Enter for newline"),
        "textarea-composer" => Some("Paste a screenshot here, it becomes an attachment above"),
        _ => None,
    }
}

struct AndroidTextarea {
    driver: AndroidExplorerDriver,
}

impl AndroidTextarea {
    fn open(mode: VisualRenderMode) -> Self {
        let mut config = AndroidExplorerConfig::from_env();
        config.ui.max_scroll_steps = ANDROID_SCROLL_STEPS;
        let mut driver = AndroidExplorerDriver::launch_with_config(mode, config)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Textarea")
            .unwrap_or_else(|error| panic!("Open Textarea panel on Android: {error}"));
        Self { driver }
    }

    fn is_in_viewport(node: &AndroidUiNode) -> bool {
        node.is_visible() && node.bounds.top >= 0 && node.bounds.bottom < 2240
    }

    fn scroll_to_top(&self) {
        for _ in 0..ANDROID_SCROLL_STEPS {
            if let Ok(Some(node)) = self.driver.node("textarea-notes-heading") {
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

impl LiveTextareaPanel for AndroidTextarea {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Tap(id) => self.tap_id(id),
            Input::TypeText(id, text) => {
                self.ensure_visible(id);
                self.driver
                    .type_text(id, text)
                    .unwrap_or_else(|error| panic!("Type into Android {id}: {error}"));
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
            Check::TextContains(id, needle) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for(
                        &format!("Android {id} text contains {needle:?}"),
                        |hierarchy| {
                            let text = hierarchy.by_id(id)?.effective_text();
                            text.trim().contains(needle).then_some(())
                        },
                    )
                    .unwrap_or_else(|error| {
                        panic!("Expected Android {id} text containing {needle:?}: {error}")
                    });
            }
            Check::Draft(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for(
                        &format!("Android {id} draft == {expected:?}"),
                        |hierarchy| {
                            let actual = hierarchy.by_id(id)?.effective_text();
                            if expected.is_empty() {
                                return (actual.is_empty() || placeholder_for(id) == Some(actual))
                                    .then_some(());
                            }
                            (actual == expected).then_some(())
                        },
                    )
                    .unwrap_or_else(|error| {
                        panic!("Expected Android {id} draft {expected:?}: {error}")
                    });
            }
            Check::DraftStartsWith(id, prefix) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for(
                        &format!("Android {id} draft starts with {prefix:?}"),
                        |hierarchy| {
                            let actual = hierarchy.by_id(id)?.effective_text();
                            actual.starts_with(prefix).then_some(())
                        },
                    )
                    .unwrap_or_else(|error| {
                        panic!("Expected Android {id} draft starting with {prefix:?}: {error}")
                    });
            }
            Check::Enabled(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for(
                        &format!("Android {id} enabled == {expected}"),
                        |hierarchy| {
                            let node = hierarchy.by_id(id)?;
                            (node.is_disabled() != expected).then_some(())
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
        let mut panel = AndroidTextarea::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after Textarea scenario");
    });
}

macro_rules! android_textarea_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn initial_sections_and_headings_render() {
                run_android_case($mode, Scenario::InitialSectionsAndHeadingsRender);
            }

            #[valtron_test]
            fn insert_replace_and_size_menu_work() {
                run_android_case($mode, Scenario::InsertReplaceAndSizeMenuWork);
            }

            #[valtron_test]
            fn composer_and_notes_typing_work() {
                run_android_case($mode, Scenario::ComposerAndNotesTypingWork);
            }

            #[valtron_test]
            fn tokens_workflow_save_restore_send_readonly_disabled() {
                run_android_case(
                    $mode,
                    Scenario::TokensWorkflowSaveRestoreSendReadonlyDisabled,
                );
            }

            #[valtron_test]
            fn theme_toggle_preserves_textarea_sections() {
                run_android_case($mode, Scenario::ThemeTogglePreservesTextareaSections);
            }
        }
    };
}

android_textarea_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_textarea_scenarios!(on_device, VisualRenderMode::OnDevice);
