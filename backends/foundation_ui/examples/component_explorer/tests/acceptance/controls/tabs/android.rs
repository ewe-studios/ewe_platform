//! Run the shared `Tabs` acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidUiNode, VisualRenderMode};

use super::{
    live_protocol::{Check, Input, LiveTabsPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::android::{AndroidExplorerConfig, AndroidExplorerDriver};

const ANDROID_SCROLL_STEPS: usize = 6;

struct AndroidTabs {
    driver: AndroidExplorerDriver,
}

impl AndroidTabs {
    fn open(mode: VisualRenderMode) -> Self {
        let mut config = AndroidExplorerConfig::from_env();
        config.ui.max_scroll_steps = 40;
        let mut driver = AndroidExplorerDriver::launch_with_config(mode, config)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Tabs")
            .unwrap_or_else(|error| panic!("Open Tabs panel on Android: {error}"));
        Self { driver }
    }

    fn is_in_viewport(id: &str, node: &AndroidUiNode) -> bool {
        let min_top = if id == "mobile-theme-toggle" { 0 } else { 220 };
        node.is_visible() && node.bounds.top >= min_top && node.bounds.bottom < 2240
    }

    fn strip_id_for(id: &str) -> Option<&'static str> {
        for (prefix, strip_id) in [
            ("tabs-standard-", "tabs-standard-strip"),
            ("tabs-underline-", "tabs-underline-strip"),
            ("tabs-pill-", "tabs-pill-strip"),
            ("tabs-outline-", "tabs-outline-strip"),
            ("tabs-segmented-", "tabs-segmented-strip"),
            ("tabs-folder-", "tabs-folder-strip"),
            ("tabs-dynamic-", "tabs-dynamic-strip"),
            ("tabs-fill-", "tabs-fill-strip"),
        ] {
            if id.starts_with(prefix) && id != strip_id {
                return Some(strip_id);
            }
        }
        None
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
        let mut node = match self.driver.scroll_to(id) {
            Ok(found) => found,
            Err(error) => {
                if let Some(strip_id) = Self::strip_id_for(id) {
                    let strip = self.ensure_visible(strip_id);
                    let y = strip.bounds.center().1;
                    let left_x = (strip.bounds.left + 80).min(strip.bounds.center().0);
                    let right_x = (strip.bounds.right - 80).max(strip.bounds.center().0);
                    let mut found = None;
                    for (from_x, to_x) in [(right_x, left_x), (left_x, right_x)] {
                        for _ in 0..6 {
                            let _ = self.driver.ui().swipe(from_x, y, to_x, y, 320);
                            let _ = self.driver.wait_for_settled();
                            if let Ok(Some(candidate)) = self.driver.node(id) {
                                if Self::is_in_viewport(id, &candidate) {
                                    found = Some(candidate);
                                    break;
                                }
                            }
                        }
                        if found.is_some() {
                            break;
                        }
                    }
                    found.unwrap_or_else(|| {
                        panic!("Scroll horizontally in {strip_id} to Android {id}: {error}")
                    })
                } else {
                    panic!("Scroll to Android {id}: {error}");
                }
            }
        };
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

impl LiveTabsPanel for AndroidTabs {
    fn supports_keyboard_roving(&self) -> bool {
        false
    }

    fn sample_overflow_collapsed(&self) -> bool {
        true
    }

    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::OpenSizeMenu => {
                self.ensure_visible("tabs-size");
                self.driver
                    .tap("tabs-size")
                    .unwrap_or_else(|error| panic!("Tap Android tabs-size: {error}"));
            }
            Input::ChooseSize(size) => {
                let id = size.id();
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::OpenWidthMenu => {
                self.ensure_visible("tabs-max-width");
                self.driver
                    .tap("tabs-max-width")
                    .unwrap_or_else(|error| panic!("Tap Android tabs-max-width: {error}"));
            }
            Input::ChooseWidth(width) => {
                let id = width.id();
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::OpenOptionsMenu => {
                self.ensure_visible("tabs-options");
                self.driver
                    .tap("tabs-options")
                    .unwrap_or_else(|error| panic!("Tap Android tabs-options: {error}"));
            }
            Input::ToggleShowMore => {
                self.ensure_visible("tabs-show-more");
                self.driver
                    .tap("tabs-show-more")
                    .unwrap_or_else(|error| panic!("Tap Android tabs-show-more: {error}"));
            }
            Input::Tap(id) | Input::TapDisabled(id) => {
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::FocusAndArrowRight(id) => {
                self.ensure_visible(id);
                let _ = self.driver.press_key("KEYCODE_DPAD_RIGHT");
            }
            Input::ActivateFocusedEnter(_) => {
                let _ = self.driver.press_key("KEYCODE_ENTER");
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
                self.driver
                    .wait_for("Android panel description", |hierarchy| {
                        hierarchy.by_text(expected).map(|_| ())
                    })
                    .unwrap_or_else(|error| {
                        panic!("Verify Android description {expected:?}: {error}")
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
            Check::TabSelected(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for(
                        &format!("Android {id} selected == {expected}"),
                        |hierarchy| {
                            let node = hierarchy.by_id(id)?;
                            let active = node.selected || node.checked;
                            (active == expected).then_some(())
                        },
                    )
                    .unwrap_or_else(|error| {
                        panic!("Verify Android {id} selected={expected}: {error}")
                    });
            }
            Check::FocusedId(expected) => {
                self.driver
                    .wait_for(&format!("Android focused == {expected}"), |hierarchy| {
                        hierarchy
                            .nodes
                            .iter()
                            .find(|node| node.focused)
                            .and_then(|node| node.id.as_deref())
                            .filter(|id| *id == expected)
                            .map(|_| ())
                    })
                    .unwrap_or_else(|error| panic!("Verify Android focus == {expected}: {error}"));
            }
            Check::TextEquals(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for_text(id, expected)
                    .unwrap_or_else(|error| panic!("Verify Android {id} == {expected:?}: {error}"));
            }
            Check::MenuChecked(menu_id, item_ids, expected) => {
                self.verify_checkable_menu(menu_id, item_ids, expected);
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
        let mut panel = AndroidTabs::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after Tabs scenario");
    });
}

macro_rules! android_tabs_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_cards_and_variants_render() {
                run_android_case($mode, Scenario::AllCardsAndVariants);
            }

            #[valtron_test]
            fn row_selection_and_shared_index_sync() {
                run_android_case($mode, Scenario::RowSelectionAndSharedIndex);
            }

            #[valtron_test]
            fn disabled_tabs_and_passive_icons_reject_input() {
                run_android_case($mode, Scenario::DisabledTabsRejectInput);
            }

            #[valtron_test]
            fn toolbar_size_and_max_width_menus_update_tabs() {
                run_android_case($mode, Scenario::ToolbarSizeAndMaxWidth);
            }

            #[valtron_test]
            fn options_show_more_overflow_menus_work() {
                run_android_case($mode, Scenario::ShowMoreOverflowMenus);
            }

            #[valtron_test]
            fn dynamic_tabs_and_sample_reset_work() {
                run_android_case($mode, Scenario::DynamicAndSampleReset);
            }

            #[valtron_test]
            fn keyboard_navigation_moves_focus_and_activates() {
                run_android_case($mode, Scenario::KeyboardNavigation);
            }

            #[valtron_test]
            fn theme_toggle_switches_appearance_and_restores() {
                run_android_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

android_tabs_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_tabs_scenarios!(on_device, VisualRenderMode::OnDevice);
