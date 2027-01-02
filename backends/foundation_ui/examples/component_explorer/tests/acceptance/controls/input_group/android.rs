//! Run the shared `InputGroup` acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidUiNode, VisualRenderMode};

use super::{
    live_protocol::{Check, Input, LiveInputGroupPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::android::{AndroidExplorerConfig, AndroidExplorerDriver};

const ANDROID_SCROLL_STEPS: usize = 24;

fn placeholder_for(id: &str) -> Option<&'static str> {
    match id {
        "input-group-default-search" => Some("Search components..."),
        "input-group-menu-filename" => Some("Enter file name"),
        "input-group-actions-project" => Some("Enter a project name"),
        "input-group-validation-email" => Some("you@example.com"),
        _ => None,
    }
}

struct AndroidInputGroup {
    driver: AndroidExplorerDriver,
}

impl AndroidInputGroup {
    fn open(mode: VisualRenderMode) -> Self {
        let mut config = AndroidExplorerConfig::from_env();
        config.ui.max_scroll_steps = ANDROID_SCROLL_STEPS;
        let mut driver = AndroidExplorerDriver::launch_with_config(mode, config)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("InputGroup")
            .unwrap_or_else(|error| panic!("Open InputGroup panel on Android: {error}"));
        Self { driver }
    }

    fn is_in_viewport(node: &AndroidUiNode) -> bool {
        node.is_visible() && node.bounds.top >= 260 && node.bounds.bottom < 2240
    }

    fn is_visible_in_viewport(node: &AndroidUiNode) -> bool {
        node.is_visible() && node.bounds.bottom > 200 && node.bounds.top < 2240
    }

    fn scroll_to_top(&self) {
        for _ in 0..ANDROID_SCROLL_STEPS {
            if let Some(node) = self
                .driver
                .node("input-group-default-heading")
                .unwrap_or_else(|error| panic!("Read Android input-group-default-heading: {error}"))
            {
                if Self::is_in_viewport(&node) {
                    return;
                }
            }
            self.driver
                .ui()
                .swipe(540, 600, 540, 1600, 450)
                .unwrap_or_else(|error| panic!("Swipe Android InputGroup toward top: {error}"));
            self.driver
                .wait_for_settled()
                .unwrap_or_else(|error| panic!("Wait for Android InputGroup settle: {error}"));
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
            if node.is_visible() && node.bounds.top < 260 {
                for _ in 0..ANDROID_SCROLL_STEPS {
                    self.driver
                        .ui()
                        .swipe(540, 600, 540, 1600, 450)
                        .unwrap_or_else(|error| panic!("Swipe Android upward for {id}: {error}"));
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
            let dy = if node.bounds.top < 260 {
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
            panic!("Android element {id} could not be scrolled into viewport [200, 2240)")
        })
    }

    fn ensure_tappable(&self, id: &str) -> AndroidUiNode {
        self.find_in_viewport(id, true).unwrap_or_else(|| {
            panic!("Android element {id} could not be scrolled into tappable viewport [260, 2240)")
        })
    }

    fn dismiss_keyboard_if_shown(&self) {
        let output = self
            .driver
            .ui()
            .shell(&["dumpsys", "input_method"])
            .unwrap_or_else(|error| panic!("Query Android input_method state: {error}"));
        if output.contains("mInputShown=true") {
            self.driver
                .press_back()
                .unwrap_or_else(|error| panic!("Dismiss Android soft keyboard: {error}"));
            self.driver.wait_for_settled().unwrap_or_else(|error| {
                panic!("Wait for Android keyboard dismiss settle: {error}")
            });
        }
    }

    fn tap_id(&self, id: &str) {
        let node = self.ensure_tappable(id);
        let (cx, cy) = node.bounds.center();
        self.driver
            .ui()
            .tap_point(cx, cy)
            .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
        self.driver
            .wait_for_settled()
            .unwrap_or_else(|error| panic!("Wait for Android settle after tap {id}: {error}"));
    }
}

impl LiveInputGroupPanel for AndroidInputGroup {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Tap(id) | Input::TryTapDisabled(id) => self.tap_id(id),
            Input::TypeText(id, text) => {
                self.ensure_tappable(id);
                self.driver
                    .type_text(id, text)
                    .unwrap_or_else(|error| panic!("Type into Android {id}: {error}"));
                if self
                    .driver
                    .node("input-group-popover-panel")
                    .unwrap_or_else(|error| {
                        panic!("Read Android input-group-popover-panel: {error}")
                    })
                    .is_none()
                {
                    self.dismiss_keyboard_if_shown();
                }
                self.driver.wait_for_settled().unwrap_or_else(|error| {
                    panic!("Wait for Android settle after typing {id}: {error}")
                });
            }
            Input::SubmitText(id, text) => {
                self.ensure_tappable(id);
                self.driver
                    .type_text(id, text)
                    .unwrap_or_else(|error| panic!("Type into Android {id}: {error}"));
                self.driver
                    .wait_for(&format!("Android {id} typed {text:?}"), |hierarchy| {
                        let actual = hierarchy.by_id(id)?.effective_text();
                        (actual == text).then_some(())
                    })
                    .unwrap_or_else(|error| {
                        panic!("Wait for Android {id} typed {text:?}: {error}")
                    });
                self.driver
                    .press_key("KEYCODE_ENTER")
                    .unwrap_or_else(|error| panic!("Press Enter on Android {id}: {error}"));
                self.driver.wait_for_settled().unwrap_or_else(|error| {
                    panic!("Wait for Android settle after submit {id}: {error}")
                });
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
            Check::Disabled(id) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for(&format!("Android {id} disabled"), |hierarchy| {
                        let node = hierarchy.by_id(id)?;
                        node.is_disabled().then_some(())
                    })
                    .unwrap_or_else(|error| panic!("Expected Android {id} disabled: {error}"));
            }
            Check::Enabled(id) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for(&format!("Android {id} enabled"), |hierarchy| {
                        let node = hierarchy.by_id(id)?;
                        (!node.is_disabled()).then_some(())
                    })
                    .unwrap_or_else(|error| panic!("Expected Android {id} enabled: {error}"));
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
        let mut panel = AndroidInputGroup::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after InputGroup scenario");
    });
}

macro_rules! android_input_group_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn initial_sections_and_default_search_render() {
                run_android_case($mode, Scenario::InitialSectionsAndDefaultSearchRender);
            }

            #[valtron_test]
            fn text_addons_and_buttons_work() {
                run_android_case($mode, Scenario::TextAddonsAndButtonsWork);
            }

            #[valtron_test]
            fn dropdown_menus_and_popover_work() {
                run_android_case($mode, Scenario::DropdownMenusAndPopoverWork);
            }

            #[valtron_test]
            fn actions_shortcut_validation_and_disabled_states() {
                run_android_case($mode, Scenario::ActionsShortcutValidationAndDisabledStates);
            }

            #[valtron_test]
            fn composers_form_and_chat_work() {
                run_android_case($mode, Scenario::ComposersFormAndChatWork);
            }

            #[valtron_test]
            fn theme_toggle_preserves_input_group_sections() {
                run_android_case($mode, Scenario::ThemeTogglePreservesInputGroupSections);
            }
        }
    };
}

android_input_group_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_input_group_scenarios!(on_device, VisualRenderMode::OnDevice);
