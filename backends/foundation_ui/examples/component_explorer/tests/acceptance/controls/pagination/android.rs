//! Run the shared `Pagination` acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidUiNode, VisualRenderMode};

use super::{
    live_protocol::{Check, Input, LivePaginationPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::android::AndroidExplorerDriver;

const ANDROID_SCROLL_STEPS: usize = 8;

struct AndroidPagination {
    driver: AndroidExplorerDriver,
}

impl AndroidPagination {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Pagination")
            .unwrap_or_else(|error| panic!("Open Pagination panel on Android: {error}"));
        Self { driver }
    }

    fn is_in_viewport(node: &AndroidUiNode) -> bool {
        node.is_visible() && node.bounds.top >= 260 && node.bounds.bottom < 2240
    }

    fn scroll_to_top(&self) {
        for _ in 0..ANDROID_SCROLL_STEPS {
            if let Some(node) = self
                .driver
                .node("pagination-size")
                .unwrap_or_else(|error| panic!("Read Android pagination-size: {error}"))
            {
                if Self::is_in_viewport(&node) {
                    return;
                }
            }
            self.driver
                .ui()
                .swipe(540, 600, 540, 1600, 450)
                .unwrap_or_else(|error| panic!("Swipe Android pagination toward top: {error}"));
            self.driver
                .wait_for_settled()
                .unwrap_or_else(|error| panic!("Wait for Android pagination to settle: {error}"));
        }
    }

    fn find_in_viewport(&self, id: &str) -> Option<AndroidUiNode> {
        if let Some(node) = self
            .driver
            .node(id)
            .unwrap_or_else(|error| panic!("Read Android {id}: {error}"))
        {
            if Self::is_in_viewport(&node) {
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
                        if Self::is_in_viewport(&updated) {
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
            if Self::is_in_viewport(&node) {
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
        Self::is_in_viewport(&node).then_some(node)
    }

    fn ensure_visible(&self, id: &str) -> AndroidUiNode {
        self.find_in_viewport(id).unwrap_or_else(|| {
            panic!("Android element {id} could not be scrolled into viewport [260, 2240)")
        })
    }
}

impl LivePaginationPanel for AndroidPagination {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Click(id) => {
                let target = if id == "pagination-page-2" {
                    self.ensure_visible("pagination-frame");
                    if self
                        .driver
                        .node("pagination-page-2")
                        .unwrap_or_else(|error| panic!("Read Android pagination-page-2: {error}"))
                        .is_some()
                    {
                        "pagination-page-2"
                    } else {
                        assert!(
                            self.driver
                                .node("pagination-next")
                                .unwrap_or_else(|error| {
                                    panic!("Read Android pagination-next: {error}")
                                })
                                .is_some(),
                            "Expected either pagination-page-2 or mobile-compact pagination-next inside pagination-frame"
                        );
                        "pagination-next"
                    }
                } else if id == "pagination-default-ellipsis-2-3" {
                    self.ensure_visible("pagination-default-frame");
                    if self
                        .driver
                        .node("pagination-default-ellipsis-2-3")
                        .unwrap_or_else(|error| {
                            panic!("Read Android pagination-default-ellipsis-2-3: {error}")
                        })
                        .is_some()
                    {
                        "pagination-default-ellipsis-2-3"
                    } else {
                        assert!(
                            self.driver
                                .node("pagination-default-ellipsis-2-4")
                                .unwrap_or_else(|error| {
                                    panic!("Read Android pagination-default-ellipsis-2-4: {error}")
                                })
                                .is_some(),
                            "Expected either pagination-default-ellipsis-2-3 or mobile-compact pagination-default-ellipsis-2-4 inside pagination-default-frame"
                        );
                        "pagination-default-ellipsis-2-4"
                    }
                } else {
                    id
                };
                let node = self.ensure_visible(target);
                let (cx, cy) = node.bounds.center();
                self.driver
                    .ui()
                    .tap_point(cx, cy)
                    .unwrap_or_else(|error| panic!("Tap Android {target}: {error}"));
                self.driver.wait_for_settled().unwrap_or_else(|error| {
                    panic!("Wait for Android settle after {target}: {error}")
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
        let mut panel = AndroidPagination::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after Pagination scenario");
    });
}

macro_rules! android_pagination_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn initial_gallery_sections_render() {
                run_android_case($mode, Scenario::InitialGallerySectionsRender);
            }

            #[valtron_test]
            fn navigate_default_visible_and_compact_pagers() {
                run_android_case($mode, Scenario::NavigateDefaultVisibleAndCompactPagers);
            }

            #[valtron_test]
            fn select_sizes_from_menu() {
                run_android_case($mode, Scenario::SelectSizesFromMenu);
            }

            #[valtron_test]
            fn theme_toggle_preserves_pagination() {
                run_android_case($mode, Scenario::ThemeTogglePreservesPagination);
            }
        }
    };
}

android_pagination_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_pagination_scenarios!(on_device, VisualRenderMode::OnDevice);
