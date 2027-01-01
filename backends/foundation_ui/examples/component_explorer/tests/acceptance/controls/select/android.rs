//! Run the shared `Select` acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidUiNode, VisualRenderMode};

use super::{
    live_protocol::{Check, Input, LiveSelectPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::android::AndroidExplorerDriver;

const ANDROID_SCROLL_STEPS: usize = 6;

struct AndroidSelect {
    driver: AndroidExplorerDriver,
}

impl AndroidSelect {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Select")
            .unwrap_or_else(|error| panic!("Open Select panel on Android: {error}"));
        Self { driver }
    }

    fn is_in_viewport(id: &str, node: &AndroidUiNode) -> bool {
        let min_top = if id == "mobile-theme-toggle" { 0 } else { 220 };
        node.is_visible() && node.bounds.top >= min_top && node.bounds.bottom < 2240
    }

    fn ensure_visible(&self, id: &str) -> AndroidUiNode {
        if let Ok(Some(node)) = self.driver.node(id) {
            if Self::is_in_viewport(id, &node) {
                return node;
            }
            if node.is_visible() && node.bounds.top < 220 {
                for _ in 0..ANDROID_SCROLL_STEPS {
                    let _ = self.driver.scroll_up();
                    let _ = self.driver.wait_for_settled();
                    if let Ok(Some(updated)) = self.driver.node(id) {
                        if Self::is_in_viewport(id, &updated) {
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
            if Self::is_in_viewport(id, &node) {
                break;
            }
            let dy = if node.bounds.top < 220 {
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
        node
    }
}

impl LiveSelectPanel for AndroidSelect {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::Tap(id) | Input::TapDisabled(id) => {
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::TypeText(id, text) => {
                self.ensure_visible(id);
                self.driver
                    .type_text(id, text)
                    .unwrap_or_else(|error| panic!("Type {text:?} into Android {id}: {error}"));
            }
            Input::ChooseSize(size) => {
                let id = size.id();
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::Dismiss => {
                self.driver.press_back().unwrap_or_else(|error| {
                    panic!("Press Android Back to dismiss select: {error}")
                });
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
                let node = self.ensure_visible(id);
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
            Check::ElementEnabled(id, expected) => {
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
            Check::OptionSelected(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for(
                        &format!("Android {id} selected == {expected}"),
                        |hierarchy| {
                            let node = hierarchy.by_id(id)?;
                            let active = node.checked || node.selected;
                            (active == expected).then_some(())
                        },
                    )
                    .unwrap_or_else(|error| {
                        panic!("Verify Android {id} selected={expected}: {error}")
                    });
            }
            Check::TextEquals(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for_text(id, expected)
                    .unwrap_or_else(|error| panic!("Verify Android {id} == {expected:?}: {error}"));
            }
            Check::InputValueEquals(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for_text(id, expected)
                    .unwrap_or_else(|error| panic!("Verify Android {id} == {expected:?}: {error}"));
            }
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

fn run_android_case(mode: VisualRenderMode, scenario: Scenario) {
    block_on_future_scoped(async move {
        let mut panel = AndroidSelect::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after Select scenario");
    });
}

macro_rules! android_select_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_cards_and_variants_render() {
                run_android_case($mode, Scenario::AllCardsAndVariants);
            }

            #[valtron_test]
            fn search_and_clear_country_works() {
                run_android_case($mode, Scenario::SearchAndClearCountry);
            }

            #[valtron_test]
            fn menu_width_and_long_title_truncate() {
                run_android_case($mode, Scenario::MenuWidthAndLongTitle);
            }

            #[valtron_test]
            fn disabled_select_rejects_input() {
                run_android_case($mode, Scenario::DisabledRejectsInput);
            }

            #[valtron_test]
            fn title_prefix_and_menu_height_update_independently() {
                run_android_case($mode, Scenario::TitlePrefixAndMenuHeight);
            }

            #[valtron_test]
            fn variable_item_height_options_render_and_select() {
                run_android_case($mode, Scenario::VariableItemHeight);
            }

            #[valtron_test]
            fn search_language_and_empty_dismiss_work() {
                run_android_case($mode, Scenario::SearchAndEmptyDismiss);
            }

            #[valtron_test]
            fn custom_appearance_phone_and_send_work() {
                run_android_case($mode, Scenario::CustomAppearancePhoneAndSend);
            }

            #[valtron_test]
            fn toolbar_size_and_options_menus_update_selects() {
                run_android_case($mode, Scenario::ToolbarSizeAndOptions);
            }

            #[valtron_test]
            fn theme_toggle_switches_appearance_and_restores() {
                run_android_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

android_select_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_select_scenarios!(on_device, VisualRenderMode::OnDevice);
