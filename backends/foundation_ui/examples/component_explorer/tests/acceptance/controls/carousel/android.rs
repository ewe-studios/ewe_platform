//! Verify `Carousel` bi-directional swipe and cross-axis scroll on Android in both render modes.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidBounds, AndroidUiNode, VisualRenderMode};

use crate::support::android::AndroidExplorerDriver;

const ANDROID_SCROLL_STEPS: usize = 6;

#[derive(Clone, Copy)]
#[allow(clippy::enum_variant_names)]
enum AndroidScenario {
    Horizontal,
    Vertical,
    LoopingAndControlled,
}

struct AndroidCarousel {
    driver: AndroidExplorerDriver,
}

impl AndroidCarousel {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Carousel")
            .unwrap_or_else(|error| panic!("Open Carousel panel on Android: {error}"));
        Self { driver }
    }

    fn is_in_viewport(node: &AndroidUiNode) -> bool {
        node.is_visible() && node.bounds.top >= 120 && node.bounds.bottom <= 2120
    }

    fn find_in_viewport(&self, id: &str) -> Option<AndroidUiNode> {
        if let Ok(Some(node)) = self.driver.node(id) {
            if Self::is_in_viewport(&node) {
                return Some(node);
            }
            if node.is_visible() && node.bounds.top < 120 {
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
        for _ in 0..3 {
            if Self::is_in_viewport(&node) {
                return Some(node);
            }
            let dy = if node.bounds.top < 120 {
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
        self.find_in_viewport(id)
            .unwrap_or_else(|| panic!("Android element {id} remained outside viewport [120, 2120]"))
    }

    fn swipe_horizontal(&self, bounds: AndroidBounds, left_to_next: bool) {
        let (_, y) = bounds.center();
        let inset = (bounds.width() * 15 + 50) / 100;
        let left_x = bounds.left + inset.max(16);
        let right_x = bounds.right - inset.max(16);
        let (x1, x2) = if left_to_next {
            (right_x, left_x)
        } else {
            (left_x, right_x)
        };
        self.driver
            .ui()
            .swipe(x1, y, x2, y, 220)
            .expect("Swipe horizontally across Android carousel");
        let _ = self.driver.wait_for_settled();
    }

    fn swipe_vertical(&self, bounds: AndroidBounds, up_to_next: bool) {
        let (x, _) = bounds.center();
        let inset = (bounds.height() * 15 + 50) / 100;
        let top_y = bounds.top + inset.max(16);
        let bottom_y = bounds.bottom - inset.max(16);
        let (y1, y2) = if up_to_next {
            (bottom_y, top_y)
        } else {
            (top_y, bottom_y)
        };
        self.driver
            .ui()
            .swipe(x, y1, x, y2, 220)
            .expect("Swipe vertically across Android carousel");
        let _ = self.driver.wait_for_settled();
    }

    fn wait_present(&self, id: &str) {
        self.driver
            .wait_for(&format!("Android {id} present"), |hierarchy| {
                hierarchy.by_id(id).map(|_| ())
            })
            .unwrap_or_else(|error| panic!("Expected Android {id} present: {error}"));
    }

    fn wait_absent(&self, id: &str) {
        self.driver
            .wait_for(&format!("Android {id} absent"), |hierarchy| {
                hierarchy.by_id(id).is_none().then_some(())
            })
            .unwrap_or_else(|error| panic!("Expected Android {id} absent: {error}"));
    }

    fn run(self, scenario: AndroidScenario) {
        match scenario {
            AndroidScenario::Horizontal => {
                let track = self.ensure_visible("carousel-horizontal");
                self.wait_present("carousel-horizontal-slide-1");
                self.wait_absent("carousel-horizontal-slide-2");

                // Horizontal swipe left advances; swipe right retreats.
                self.swipe_horizontal(track.bounds, true);
                self.wait_present("carousel-horizontal-slide-2");
                self.wait_absent("carousel-horizontal-slide-1");

                self.swipe_horizontal(track.bounds, false);
                self.wait_present("carousel-horizontal-slide-1");
                self.wait_absent("carousel-horizontal-slide-2");

                // Cross-axis vertical swipe does not advance the horizontal carousel.
                let refreshed = self.ensure_visible("carousel-horizontal");
                self.swipe_vertical(refreshed.bounds, true);
                self.wait_present("carousel-horizontal-slide-1");
                self.wait_absent("carousel-horizontal-slide-2");
            }
            AndroidScenario::Vertical => {
                let track = self.ensure_visible("carousel-vertical");
                self.wait_present("carousel-vertical-slide-1");
                self.wait_present("carousel-vertical-slide-2");
                self.wait_absent("carousel-vertical-slide-3");

                // Vertical swipe up advances; swipe down retreats.
                self.swipe_vertical(track.bounds, true);
                self.wait_present("carousel-vertical-slide-2");
                self.wait_present("carousel-vertical-slide-3");
                self.wait_absent("carousel-vertical-slide-1");

                self.swipe_vertical(track.bounds, false);
                self.wait_present("carousel-vertical-slide-1");
                self.wait_present("carousel-vertical-slide-2");
                self.wait_absent("carousel-vertical-slide-3");

                // Cross-axis horizontal swipe does not advance the vertical carousel.
                self.swipe_horizontal(track.bounds, true);
                self.wait_present("carousel-vertical-slide-1");
                self.wait_present("carousel-vertical-slide-2");
                self.wait_absent("carousel-vertical-slide-3");
            }
            AndroidScenario::LoopingAndControlled => {
                let looped = self.ensure_visible("carousel-looped");
                self.wait_present("carousel-looped-slide-1");
                self.swipe_horizontal(looped.bounds, false);
                self.wait_present("carousel-looped-slide-4");
                self.swipe_horizontal(looped.bounds, true);
                self.wait_present("carousel-looped-slide-1");

                self.ensure_visible("carousel-controlled");
                self.ensure_visible("carousel-controlled-report");
                self.driver
                    .wait_for_text("carousel-controlled-report", "Selected slide: 2")
                    .expect("Initial controlled report");
                let controlled = self.ensure_visible("carousel-controlled");
                self.swipe_horizontal(controlled.bounds, true);
                self.ensure_visible("carousel-controlled-report");
                self.driver
                    .wait_for_text("carousel-controlled-report", "Selected slide: 3")
                    .expect("Controlled report after swipe left");
                let controlled = self.ensure_visible("carousel-controlled");
                self.swipe_horizontal(controlled.bounds, false);
                self.ensure_visible("carousel-controlled-report");
                self.driver
                    .wait_for_text("carousel-controlled-report", "Selected slide: 2")
                    .expect("Controlled report after swipe right");
            }
        }
        self.driver
            .close()
            .expect("Close Android Component Explorer after Carousel scenario");
    }
}

fn run_android_case(mode: VisualRenderMode, scenario: AndroidScenario) {
    block_on_future_scoped(async move {
        AndroidCarousel::open(mode).run(scenario);
    });
}

macro_rules! android_carousel_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn horizontal_swipe_and_cross_axis_guard() {
                run_android_case($mode, AndroidScenario::Horizontal);
            }

            #[valtron_test]
            fn vertical_swipe_and_cross_axis_guard() {
                run_android_case($mode, AndroidScenario::Vertical);
            }

            #[valtron_test]
            fn looping_and_controlled_bi_directional_swipe() {
                run_android_case($mode, AndroidScenario::LoopingAndControlled);
            }
        }
    };
}

android_carousel_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_carousel_scenarios!(on_device, VisualRenderMode::OnDevice);
