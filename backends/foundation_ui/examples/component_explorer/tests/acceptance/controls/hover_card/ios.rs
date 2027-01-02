//! Run the shared `HoverCard` acceptance scenarios against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    live_protocol::{Check, Input, LiveHoverCardPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;
const MAX_VIEWPORT_HEIGHT: f64 = 860.0;

struct IosHoverCard<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosHoverCard<'_> {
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

    async fn scroll_to_top(&mut self) {
        for _ in 0..MAX_SCROLL_STEPS {
            if let Ok(state) = self.driver.read_element("hover-card-heading-1").await {
                if Self::is_visible_element(&state) {
                    return;
                }
            }
            let _ = self.driver.scroll("down", None).await;
            let _ = self.driver.wait_settled().await;
        }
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
        assert!(
            self.scroll_to_element(id, false).await,
            "Scroll iOS element {id} into viewport [0.0, {MAX_VIEWPORT_HEIGHT})"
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

impl LiveHoverCardPanel for IosHoverCard<'_> {
    async fn act(&mut self, input: Input) {
        match input {
            Input::Observe | Input::Hover(_) => {}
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
            Check::Title(expected) => {
                self.scroll_to_top().await;
                self.wait_for_text("panel-title", expected).await;
            }
            Check::Description(expected) => {
                self.scroll_to_top().await;
                self.wait_for_text("panel-description", expected).await;
            }
            Check::ElementVisible(id) => {
                assert!(
                    self.scroll_to_element(id, false).await,
                    "Expected iOS element {id} visible in viewport [0.0, {MAX_VIEWPORT_HEIGHT})"
                );
            }
            Check::TextEquals(id, expected) => {
                self.wait_for_text(id, expected).await;
            }
            Check::CardHiddenFromTouch(card_id) => {
                self.driver
                    .wait_for_element(card_id, &format!("iOS #{card_id} hidden"), |state| {
                        !state.exists
                    })
                    .await
                    .unwrap_or_else(|error| {
                        panic!("Expected iOS desktop hover card {card_id} hidden: {error}")
                    });
            }
            Check::CardRevealed { .. } | Check::CardHiddenOnWeb(_) => {}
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
            .open_panel("HoverCard")
            .await
            .expect("Open HoverCard panel on iOS");
        let mut panel = IosHoverCard {
            driver: &mut driver,
        };
        run_scenario(&mut panel, scenario).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! ios_hover_card_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_sections_and_triggers_render() {
                run_ios_case($mode, Scenario::AllSectionsAndTriggers);
            }

            #[valtron_test]
            fn default_and_rich_content_cards_stay_hidden_on_touch() {
                run_ios_case($mode, Scenario::DefaultAndRichContentReveal);
            }

            #[valtron_test]
            fn long_content_and_timing_cards_stay_hidden_on_touch() {
                run_ios_case($mode, Scenario::LongContentAndTimingCards);
            }

            #[valtron_test]
            fn position_anchor_cards_stay_hidden_on_touch() {
                run_ios_case($mode, Scenario::PositionAnchorsReveal);
            }

            #[valtron_test]
            fn theme_toggle_preserves_hover_card_gallery() {
                run_ios_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

ios_hover_card_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
ios_hover_card_scenarios!(on_device, VisualRenderMode::OnDevice);
