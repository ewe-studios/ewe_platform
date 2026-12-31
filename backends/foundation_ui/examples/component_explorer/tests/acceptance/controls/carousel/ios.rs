//! Verify `Carousel` bi-directional swipe and cross-axis scroll on iOS in both render modes.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;
const MAX_VIEWPORT_HEIGHT: f64 = 860.0;

#[derive(Clone, Copy)]
#[allow(clippy::enum_variant_names)]
enum IosScenario {
    HorizontalSwipe,
    VerticalSwipe,
    LoopingAndControlledSwipe,
}

struct IosCarousel<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosCarousel<'_> {
    fn is_on_screen(state: &IosElementState) -> bool {
        state.exists
            && (state.hittable || !state.enabled)
            && state.frame.is_some_and(|frame| {
                frame.y >= 0.0
                    && frame.y < MAX_VIEWPORT_HEIGHT
                    && frame.width > 0.0
                    && frame.height > 0.0
            })
    }

    async fn scroll_to_element(&mut self, id: &str) -> bool {
        if let Ok(state) = self.driver.read_element(id).await {
            if Self::is_on_screen(&state) {
                return true;
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let direction = match self.driver.read_element(id).await {
                Ok(state) if Self::is_on_screen(&state) => return true,
                Ok(state) if state.exists && state.frame.is_some_and(|frame| frame.y < 0.0) => {
                    "down"
                }
                _ => "up",
            };
            let _ = self.driver.scroll(direction, None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_on_screen(&state) {
                    return true;
                }
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let _ = self.driver.scroll("down", None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_on_screen(&state) {
                    return true;
                }
            }
        }
        false
    }

    async fn wait_enabled(&mut self, id: &str, expected: bool) {
        let description = format!("iOS #{id} enabled == {expected}");
        self.driver
            .wait_for_element(id, &description, |state| {
                state.exists && state.enabled == expected
            })
            .await
            .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
    }

    async fn wait_text(&mut self, id: &str, expected: &str) {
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

    async fn swipe(&mut self, id: &str, direction: &str) {
        self.driver
            .scroll(direction, Some(id))
            .await
            .unwrap_or_else(|error| panic!("Swipe {direction} on iOS #{id}: {error}"));
        let _ = self.driver.wait_settled().await;
    }

    async fn run(&mut self, scenario: IosScenario) {
        match scenario {
            IosScenario::HorizontalSwipe => {
                assert!(
                    self.scroll_to_element("carousel-horizontal").await,
                    "Locate carousel-horizontal"
                );
                self.wait_enabled("carousel-horizontal-previous", false)
                    .await;
                self.wait_enabled("carousel-horizontal-next", true).await;

                // Horizontal swipe left advances; swipe right retreats.
                self.swipe("carousel-horizontal", "left").await;
                self.wait_enabled("carousel-horizontal-previous", true)
                    .await;
                self.wait_enabled("carousel-horizontal-next", true).await;

                self.swipe("carousel-horizontal", "right").await;
                self.wait_enabled("carousel-horizontal-previous", false)
                    .await;

                // Cross-axis vertical swipe does not advance the horizontal carousel.
                self.swipe("carousel-horizontal", "up").await;
                self.wait_enabled("carousel-horizontal-previous", false)
                    .await;
            }
            IosScenario::VerticalSwipe => {
                assert!(
                    self.scroll_to_element("carousel-vertical").await,
                    "Locate carousel-vertical"
                );
                self.wait_enabled("carousel-vertical-previous", false).await;
                self.wait_enabled("carousel-vertical-next", true).await;

                // Vertical swipe up advances; swipe down retreats.
                self.swipe("carousel-vertical", "up").await;
                self.wait_enabled("carousel-vertical-previous", true).await;
                self.wait_enabled("carousel-vertical-next", false).await;

                self.swipe("carousel-vertical", "down").await;
                self.wait_enabled("carousel-vertical-previous", false).await;
                self.wait_enabled("carousel-vertical-next", true).await;

                // Cross-axis horizontal swipe does not advance the vertical carousel.
                self.swipe("carousel-vertical", "left").await;
                self.wait_enabled("carousel-vertical-previous", false).await;
            }
            IosScenario::LoopingAndControlledSwipe => {
                assert!(
                    self.scroll_to_element("carousel-controlled").await,
                    "Locate carousel-controlled"
                );
                self.wait_text("carousel-controlled-report", "Selected slide: 2")
                    .await;
                self.swipe("carousel-controlled", "left").await;
                self.wait_text("carousel-controlled-report", "Selected slide: 3")
                    .await;
                self.swipe("carousel-controlled", "right").await;
                self.wait_text("carousel-controlled-report", "Selected slide: 2")
                    .await;

                assert!(
                    self.scroll_to_element("carousel-looped").await,
                    "Locate carousel-looped"
                );
                self.swipe("carousel-looped", "right").await;
                self.driver
                    .wait_for_element(
                        "carousel-looped-slide-4",
                        "looped slide 4 visible",
                        |state| state.exists && state.hittable,
                    )
                    .await
                    .expect("Looped carousel wraps to slide 4 on swipe right");
                self.swipe("carousel-looped", "left").await;
                self.driver
                    .wait_for_element(
                        "carousel-looped-slide-1",
                        "looped slide 1 visible",
                        |state| state.exists && state.hittable,
                    )
                    .await
                    .expect("Looped carousel wraps back to slide 1 on swipe left");
            }
        }
    }
}

fn run_ios_case(mode: VisualRenderMode, scenario: IosScenario) {
    block_on_future_scoped(async move {
        let mut driver = IosExplorerDriver::start(mode)
            .await
            .unwrap_or_else(|error| panic!("Start iOS Explorer ({mode:?}): {error}"));
        driver
            .open_panel("Carousel")
            .await
            .expect("Open Carousel panel on iOS");
        let mut panel = IosCarousel {
            driver: &mut driver,
        };
        panel.run(scenario).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! ios_carousel_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn horizontal_swipe_and_cross_axis_guard() {
                run_ios_case($mode, IosScenario::HorizontalSwipe);
            }

            #[valtron_test]
            fn vertical_swipe_and_cross_axis_guard() {
                run_ios_case($mode, IosScenario::VerticalSwipe);
            }

            #[valtron_test]
            fn looping_and_controlled_bi_directional_swipe() {
                run_ios_case($mode, IosScenario::LoopingAndControlledSwipe);
            }
        }
    };
}

ios_carousel_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
ios_carousel_scenarios!(on_device, VisualRenderMode::OnDevice);
