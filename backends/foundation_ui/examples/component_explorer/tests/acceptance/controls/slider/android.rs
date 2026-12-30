//! Run the shared `Slider` acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidUiNode, VisualRenderMode};

use super::{
    live_protocol::{Check, Input, LiveSliderPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::android::AndroidExplorerDriver;

const ANDROID_SCROLL_STEPS: usize = 6;
const OPTION_IDS: [&str; 1] = ["slider-disabled"];

struct AndroidSlider {
    driver: AndroidExplorerDriver,
}

impl AndroidSlider {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Slider")
            .unwrap_or_else(|error| panic!("Open Slider panel on Android: {error}"));
        Self { driver }
    }

    fn is_in_viewport(node: &AndroidUiNode) -> bool {
        node.is_visible() && node.bounds.top >= 0 && node.bounds.bottom < 2240
    }

    fn target_id(id: &str) -> &str {
        match id {
            "slider-price-lower" | "slider-price-upper" => "slider-price",
            other => other,
        }
    }

    fn ensure_visible(&self, id: &str) -> AndroidUiNode {
        let lookup = Self::target_id(id);
        if let Ok(Some(node)) = self.driver.node(lookup) {
            if Self::is_in_viewport(&node) {
                return node;
            }
            if node.is_visible() && node.bounds.top < 0 {
                for _ in 0..ANDROID_SCROLL_STEPS {
                    let _ = self.driver.scroll_up();
                    let _ = self.driver.wait_for_settled();
                    if let Ok(Some(updated)) = self.driver.node(lookup) {
                        if Self::is_in_viewport(&updated) {
                            return updated;
                        }
                    }
                }
            }
        }
        let mut node = self
            .driver
            .scroll_to(lookup)
            .unwrap_or_else(|error| panic!("Scroll to Android {lookup}: {error}"));
        for _ in 0..3 {
            if Self::is_in_viewport(&node) {
                return node;
            }
            let dy = if node.bounds.top < 0 {
                -((340 - node.bounds.top).clamp(160, 800))
            } else {
                (node.bounds.top - 340).clamp(160, 800)
            };
            let _ = self.driver.ui().swipe(540, 1400, 540, 1400 - dy, 650);
            let _ = self.driver.wait_for_settled();
            if let Ok(Some(updated)) = self.driver.node(lookup) {
                if updated.is_visible() {
                    node = updated;
                }
            }
        }
        assert!(
            node.bounds.top >= 0 && node.bounds.bottom < 2240,
            "Android element {lookup} remained clipped outside viewport: {:?}",
            node.bounds
        );
        node
    }

    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        reason = "Pixel bounds convert cleanly to swipe points on Android"
    )]
    fn swipe_slider(&self, id: &str, fraction: f32, vertical: bool) {
        let node = self.ensure_visible(id);
        let clamped = fraction.clamp(0.0, 1.0);
        if vertical && node.bounds.height() > node.bounds.width() {
            let x = node.bounds.center().0;
            let start_y = node.bounds.center().1;
            let target_y =
                (node.bounds.bottom as f32 - clamped * node.bounds.height() as f32) as i32;
            let _ = self.driver.ui().swipe(x, start_y, x, target_y, 260);
        } else {
            let y = node.bounds.center().1;
            let start_x = match id {
                "slider-price-lower" => node.bounds.left + node.bounds.width() / 8,
                "slider-price-upper" => node.bounds.left + node.bounds.width() / 2,
                _ => node.bounds.center().0,
            };
            let target_x = (node.bounds.left as f32 + clamped * node.bounds.width() as f32) as i32;
            let _ = self.driver.ui().swipe(start_x, y, target_x, y, 260);
        }
        let _ = self.driver.wait_for_settled();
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

impl LiveSliderPanel for AndroidSlider {
    fn supports_keyboard_stepping(&self) -> bool {
        false
    }

    fn supports_scale_and_axis_inspection(&self) -> bool {
        false
    }

    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe | Input::KeySlider { .. } => {}
            Input::OpenOptions => {
                self.ensure_visible("slider-options");
                self.driver
                    .tap("slider-options")
                    .unwrap_or_else(|error| panic!("Tap Android slider-options: {error}"));
            }
            Input::ToggleDisabled => {
                self.ensure_visible("slider-disabled");
                self.driver
                    .tap("slider-disabled")
                    .unwrap_or_else(|error| panic!("Tap Android slider-disabled: {error}"));
            }
            Input::Tap(id) => {
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::SetSlider {
                id,
                fraction,
                vertical,
                ..
            } => {
                self.swipe_slider(id, fraction, vertical);
            }
            Input::SetDisabledSlider { id, .. } => {
                self.swipe_slider(id, 0.3, false);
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
            Check::ElementVisible(id) => {
                let node = self.ensure_visible(id);
                assert!(
                    node.is_visible(),
                    "Expected Android element {id} to be visible"
                );
            }
            Check::ElementPresent(id, expected) => {
                if expected {
                    self.ensure_visible(id);
                } else {
                    self.driver
                        .wait_for_id_absent(id)
                        .unwrap_or_else(|error| panic!("Expected Android {id} absent: {error}"));
                }
            }
            Check::OptionsMenu(expected) => {
                self.verify_checkable_menu("slider-options-choices", &OPTION_IDS, expected);
            }
            Check::TextEquals(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for_text(id, expected)
                    .unwrap_or_else(|error| panic!("Verify Android {id} == {expected:?}: {error}"));
            }
            Check::SliderValue(_, _) | Check::SliderVertical(_, _) | Check::SliderScale(_, _) => {}
            Check::SliderEnabled(id, expected) => {
                let lookup = Self::target_id(id);
                self.ensure_visible(lookup);
                self.driver
                    .wait_for(
                        &format!("Android {lookup} enabled == {expected}"),
                        |hierarchy| {
                            let node = hierarchy.by_id(lookup)?;
                            (node.enabled == expected).then_some(())
                        },
                    )
                    .unwrap_or_else(|error| {
                        panic!("Verify Android {lookup} enabled={expected}: {error}")
                    });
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
        let mut panel = AndroidSlider::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after Slider scenario");
    });
}

macro_rules! android_slider_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_cards_and_variants_render() {
                run_android_case($mode, Scenario::AllCardsAndVariants);
            }

            #[valtron_test]
            fn single_range_and_reverse_slider_interactions() {
                run_android_case($mode, Scenario::SingleRangeAndReverse);
            }

            #[valtron_test]
            fn temperature_color_picker_speed_and_level_interactions() {
                run_android_case($mode, Scenario::TemperatureColorSpeedAndLevel);
            }

            #[valtron_test]
            fn options_menu_and_disabled_state_lock_all_tracks() {
                run_android_case($mode, Scenario::OptionsAndDisabled);
            }

            #[valtron_test]
            fn theme_toggle_switches_appearance_and_restores() {
                run_android_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

android_slider_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_slider_scenarios!(on_device, VisualRenderMode::OnDevice);
