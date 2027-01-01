//! Run the shared `Input` acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use super::{
    live_protocol::{Check, Input, LiveInputPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::android::{AndroidExplorerConfig, AndroidExplorerDriver};

const SIZE_IDS: [&str; 4] = [
    "input-story-size-xsmall",
    "input-story-size-small",
    "input-story-size-medium",
    "input-story-size-large",
];

fn placeholder_for(id: &str) -> Option<&'static str> {
    match id {
        "input-default-2" => Some("Enter text here..."),
        "input-state-password" => Some("Enter your password..."),
        "input-prefix" => Some("Search some thing..."),
        "input-both" => Some("This input have prefix and suffix."),
        "input-suffix" => Some("This input only support [a-zA-Z0-9] characters."),
        "input-complete" => Some("Search account..."),
        "input-escape" => Some("Enter text and clear it by pressing ESC"),
        _ => None,
    }
}

struct AndroidInput {
    driver: AndroidExplorerDriver,
}

impl AndroidInput {
    fn open(mode: VisualRenderMode) -> Self {
        let mut config = AndroidExplorerConfig::from_env();
        config.ui.max_scroll_steps = 24;
        let mut driver = AndroidExplorerDriver::launch_with_config(mode, config)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Input")
            .unwrap_or_else(|error| panic!("Open Input panel on Android: {error}"));
        Self { driver }
    }

    fn ensure_visible_with_max_bottom(&self, id: &str, max_bottom: i32) {
        let min_top = if id == "mobile-theme-toggle" { 0 } else { 220 };
        let mut node = self
            .driver
            .scroll_to(id)
            .unwrap_or_else(|error| panic!("Scroll to Android {id}: {error}"));
        for _ in 0..4 {
            if node.bounds.top >= min_top && node.bounds.bottom < max_bottom {
                break;
            }
            let dy = if node.bounds.top < min_top {
                -((340 - node.bounds.top).clamp(160, 800))
            } else {
                (node.bounds.top - 340).clamp(160, 800)
            };
            let _ = self.driver.ui().swipe(540, 1100, 540, 1100 - dy, 650);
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

    fn ensure_visible(&self, id: &str) {
        self.ensure_visible_with_max_bottom(id, 2240);
    }

    fn verify_checkable_menu(&self, menu_id: &str, item_ids: &[&str], expected: &[(&str, bool)]) {
        self.ensure_visible(menu_id);
        self.driver
            .wait_for(
                &format!("Android {menu_id} entries {expected:?}"),
                |hierarchy| {
                    for (id, (label, checked)) in item_ids.iter().zip(expected.iter()) {
                        let node = hierarchy.by_id(id)?;
                        let text = node.effective_text().replace('✓', "");
                        if text.trim() != *label {
                            return None;
                        }
                        let is_checked =
                            node.checked || node.selected || node.effective_text().contains('✓');
                        if is_checked != *checked {
                            return None;
                        }
                    }
                    Some(())
                },
            )
            .unwrap_or_else(|error| panic!("Verify Android {menu_id} {expected:?}: {error}"));
    }
}

impl LiveInputPanel for AndroidInput {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::OpenSizes => {
                self.ensure_visible("input-story-size");
                self.driver
                    .tap("input-story-size")
                    .unwrap_or_else(|error| panic!("Tap Android input-story-size: {error}"));
            }
            Input::ChooseSize(size) => {
                let id = size.id();
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::Tap(id) => {
                self.ensure_visible_with_max_bottom(id, 1200);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::TypeText(id, text) => {
                self.ensure_visible_with_max_bottom(id, 1200);
                self.driver
                    .type_text(id, text)
                    .unwrap_or_else(|error| panic!("Type into Android {id}: {error}"));
            }
            Input::SubmitText(id, text) => {
                self.ensure_visible_with_max_bottom(id, 1200);
                self.driver
                    .type_text(id, text)
                    .unwrap_or_else(|error| panic!("Type into Android {id}: {error}"));
                self.driver
                    .press_key("KEYCODE_ENTER")
                    .unwrap_or_else(|error| panic!("Press Enter on Android {id}: {error}"));
            }
            Input::ToggleTheme => {
                self.ensure_visible("mobile-theme-toggle");
                self.driver
                    .tap("mobile-theme-toggle")
                    .unwrap_or_else(|error| panic!("Tap Android mobile-theme-toggle: {error}"));
            }
        }
        let _ = self.driver.wait_for_settled();
        ready(())
    }

    #[allow(clippy::too_many_lines)]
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
            Check::SizeLabel(expected) => {
                self.ensure_visible("input-story-size");
                self.driver
                    .wait_for_text("input-story-size", expected)
                    .unwrap_or_else(|error| {
                        panic!("Verify Android input-story-size == {expected:?}: {error}")
                    });
            }
            Check::ElementVisible(id) | Check::FieldMasked(id, _) | Check::FieldReadOnly(id, _) => {
                self.ensure_visible(id);
                assert!(
                    self.driver.is_visible(id).unwrap_or(false),
                    "Expected Android element {id} to be visible"
                );
            }
            Check::ElementAbsent(target_id) => {
                self.driver
                    .wait_for_id_absent(target_id)
                    .unwrap_or_else(|error| panic!("Expected Android {target_id} absent: {error}"));
            }
            Check::SizeMenuClosed => {
                self.driver
                    .wait_for_id_absent("input-story-size-menu")
                    .unwrap_or_else(|error| {
                        panic!("Expected Android input-story-size-menu absent: {error}")
                    });
            }
            Check::SizesMenu(expected) => {
                self.verify_checkable_menu("input-story-size-menu", &SIZE_IDS, expected);
            }
            Check::TextEquals(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for_text(id, expected)
                    .unwrap_or_else(|error| panic!("Verify Android {id} == {expected:?}: {error}"));
            }
            Check::TextContains(id, expected) => self.verify_text_contains(id, expected),
            Check::FieldValue(id, expected) => self.verify_field_value(id, expected),
            Check::FieldEnabled(id, expected) => self.verify_field_enabled(id, expected),
            Check::FieldPlaceholder(id, expected) => self.verify_field_placeholder(id, expected),
            Check::IsDark(expected) => {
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

impl AndroidInput {
    fn verify_text_contains(&self, id: &str, expected: &str) {
        self.ensure_visible(id);
        self.driver
            .wait_for(
                &format!("Android {id} contains {expected:?}"),
                |hierarchy| {
                    let node = hierarchy.by_id(id)?;
                    node.effective_text().contains(expected).then_some(())
                },
            )
            .unwrap_or_else(|error| panic!("Verify Android {id} contains {expected:?}: {error}"));
    }

    fn verify_field_value(&self, id: &str, expected: &str) {
        self.ensure_visible(id);
        self.driver
            .wait_for(
                &format!("Android {id} value == {expected:?}"),
                |hierarchy| {
                    let node = hierarchy.by_id(id)?;
                    let actual = node.effective_text();
                    if expected.is_empty() {
                        return (actual.is_empty() || placeholder_for(id) == Some(actual))
                            .then_some(());
                    }
                    (actual == expected).then_some(())
                },
            )
            .unwrap_or_else(|error| panic!("Verify Android {id} value {expected:?}: {error}"));
    }

    fn verify_field_enabled(&self, id: &str, expected: bool) {
        self.ensure_visible(id);
        self.driver
            .wait_for(
                &format!("Android {id} enabled == {expected}"),
                |hierarchy| {
                    let node = hierarchy.by_id(id)?;
                    (node.enabled == expected).then_some(())
                },
            )
            .unwrap_or_else(|error| panic!("Verify Android {id} enabled={expected}: {error}"));
    }

    fn verify_field_placeholder(&self, id: &str, expected: &str) {
        self.ensure_visible(id);
        self.driver
            .wait_for(
                &format!("Android {id} placeholder == {expected:?}"),
                |hierarchy| {
                    let node = hierarchy.by_id(id)?;
                    (node.effective_text() == expected || node.content_desc == expected)
                        .then_some(())
                },
            )
            .unwrap_or_else(|error| {
                panic!("Verify Android {id} placeholder {expected:?}: {error}")
            });
    }
}

fn run_android_case(mode: VisualRenderMode, scenario: Scenario) {
    block_on_future_scoped(async move {
        let mut panel = AndroidInput::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after Input scenario");
    });
}

macro_rules! android_input_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_cards_and_variants_render() {
                run_android_case($mode, Scenario::AllCardsAndVariants);
            }

            #[valtron_test]
            fn toolbar_size_menu_switches_every_size() {
                run_android_case($mode, Scenario::ToolbarSizes);
            }

            #[valtron_test]
            fn default_clear_typing_and_password_reveal() {
                run_android_case($mode, Scenario::DefaultClearAndPassword);
            }

            #[valtron_test]
            fn prefix_format_validation_and_escape_clear() {
                run_android_case($mode, Scenario::PrefixFormatAndEscape);
            }

            #[valtron_test]
            fn context_menu_tokens_list_and_completion() {
                run_android_case($mode, Scenario::ContextTokensAndMenus);
            }

            #[valtron_test]
            fn theme_toggle_switches_appearance_and_restores() {
                run_android_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

android_input_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_input_scenarios!(on_device, VisualRenderMode::OnDevice);
