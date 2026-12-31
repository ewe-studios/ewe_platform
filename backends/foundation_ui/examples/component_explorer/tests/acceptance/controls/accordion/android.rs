//! Run the shared Accordion executable specification on Android in both render modes.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidUiNode, VisualRenderMode};

use super::{
    dsl::Steps,
    protocol::{Panel, Rect},
};
use crate::support::android::AndroidExplorerDriver;

const ANDROID_SCROLL_STEPS: usize = 5;

struct AndroidAccordion {
    driver: AndroidExplorerDriver,
}

impl AndroidAccordion {
    fn launch(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Accordion")
            .unwrap_or_else(|error| panic!("Open Accordion panel on Android: {error}"));
        Self { driver }
    }

    fn is_in_viewport(node: &AndroidUiNode) -> bool {
        node.is_visible() && node.bounds.top >= 0 && node.bounds.bottom < 2240
    }

    fn ensure_visible(&self, id: &str) -> Option<AndroidUiNode> {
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
        if let Ok(node) = self.driver.scroll_to(id) {
            if Self::is_in_viewport(&node) {
                return Some(node);
            }
            if node.bounds.top < 0 {
                let _ = self.driver.ui().swipe(540, 900, 540, 1400, 450);
            } else {
                let _ = self.driver.ui().swipe(540, 1400, 540, 900, 450);
            }
            let _ = self.driver.wait_for_settled();
            if let Ok(Some(updated)) = self.driver.node(id) {
                if Self::is_in_viewport(&updated) {
                    return Some(updated);
                }
            }
        }
        None
    }

    fn is_optional_absent(id: &str) -> bool {
        id.ends_with("-answer")
            || id.ends_with("-check")
            || id.ends_with("-choices")
            || matches!(
                id,
                "accordion-switch"
                    | "accordion-checkbox"
                    | "accordion-reset"
                    | "accordion-notices"
                    | "accordion-rich"
                    | "accordion-locked"
                    | "accordion-privacy-tag"
                    | "accordion-help-tag"
                    | "accordion-custom-description"
            )
    }

    fn quick_find(&self, id: &str) -> Option<AndroidUiNode> {
        if let Ok(Some(node)) = self.driver.node(id) {
            if Self::is_in_viewport(&node) {
                return Some(node);
            }
            return self.ensure_visible(id);
        }
        if Self::is_optional_absent(id) {
            return None;
        }
        self.ensure_visible(id)
    }
}

impl Panel for AndroidAccordion {
    fn click(&mut self, name: &str) -> impl Future<Output = ()> {
        let node = self
            .ensure_visible(name)
            .unwrap_or_else(|| panic!("Find Android element {name}"));
        if node.enabled {
            let _ = self.driver.tap(name);
            let _ = self.driver.wait_for_settled();
        }
        ready(())
    }

    fn enable_motion(&mut self) -> impl Future<Output = ()> {
        ready(())
    }

    fn angle(&self, _name: &str) -> impl Future<Output = Option<f32>> {
        ready(None)
    }

    fn advance(&mut self, _duration: Duration) -> impl Future<Output = ()> {
        ready(())
    }

    fn focus(&mut self, name: &str) -> impl Future<Output = bool> {
        let focusable = self
            .ensure_visible(name)
            .is_some_and(|node| node.enabled && node.focusable);
        ready(focusable)
    }

    fn key(&mut self, key: &str) -> impl Future<Output = ()> {
        let _ = match key {
            "escape" => self.driver.press_back(),
            "enter" => self.driver.press_key("KEYCODE_ENTER"),
            "space" => self.driver.press_key("KEYCODE_SPACE"),
            "tab" => self.driver.press_key("KEYCODE_TAB"),
            "down" => self.driver.press_key("KEYCODE_DPAD_DOWN"),
            "up" => self.driver.press_key("KEYCODE_DPAD_UP"),
            other => self.driver.press_key(other),
        };
        let _ = self.driver.wait_for_settled();
        ready(())
    }

    fn focused(&mut self) -> impl Future<Output = Option<String>> {
        let focused = self.driver.dump_hierarchy().ok().and_then(|tree| {
            tree.nodes
                .into_iter()
                .find(|n| n.focused)
                .and_then(|n| n.id)
        });
        ready(focused)
    }

    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        let value = self
            .quick_find(name)
            .map(|node| node.effective_text().trim().to_owned())
            .filter(|text| !text.is_empty());
        ready(value)
    }

    fn image(&self, _name: &str) -> impl Future<Output = Option<String>> {
        ready(None)
    }

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        #[allow(
            clippy::cast_precision_loss,
            reason = "Android screen pixel coordinates fit cleanly in f32"
        )]
        let rect = self.quick_find(name).and_then(|node| {
            node.is_visible().then_some(Rect {
                x: node.bounds.left as f32,
                y: node.bounds.top as f32,
                width: node.bounds.width() as f32,
                height: node.bounds.height() as f32,
            })
        });
        ready(rect)
    }

    fn expanded(&mut self, _name: &str) -> impl Future<Output = Option<bool>> {
        ready(None)
    }

    fn selected(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        let value = self
            .ensure_visible(name)
            .map(|node| node.selected || node.checked || node.effective_text().contains('✓'));
        ready(value)
    }

    fn checked(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        let value = self.ensure_visible(name).map(|node| node.checked);
        ready(value)
    }

    fn outlined(&mut self, _name: &str) -> impl Future<Output = bool> {
        ready(false)
    }

    fn outline_color(&mut self, _name: &str) -> impl Future<Output = Option<[u8; 4]>> {
        ready(None)
    }

    fn fills(&mut self, _name: &str) -> impl Future<Output = Vec<[u8; 4]>> {
        ready(Vec::new())
    }

    fn enforces_desktop_px(&self) -> bool {
        false
    }

    fn supports_paint_inspection(&self) -> bool {
        false
    }

    fn supports_image_names(&self) -> bool {
        false
    }

    fn supports_expanded_attr(&self) -> bool {
        false
    }
}

macro_rules! register_android_case {
    ($mode:expr, $scenario:ident) => {
        #[valtron_test]
        fn $scenario() {
            block_on_future_scoped(async {
                let panel = AndroidAccordion::launch($mode);
                let mut steps = Steps(panel);
                steps.$scenario().await;
                steps
                    .0
                    .driver
                    .close()
                    .expect("Close Android Component Explorer after Accordion scenario");
            });
        }
    };
}

macro_rules! register_android_modes {
    ($($scenario:ident),+ $(,)?) => {
        mod server_rendered {
            use super::*;

            $(register_android_case!(VisualRenderMode::ServerRendered, $scenario);)+
        }

        mod on_device {
            use super::*;

            $(register_android_case!(VisualRenderMode::OnDevice, $scenario);)+
        }
    };
}

register_android_modes!(
    open_accordion,
    expand_content,
    activate_switch,
    select_checkbox,
    multiple_animation,
    close_animation,
    disabled_item,
    privacy,
    disable_both,
    blocked_content,
    enable_icons,
    border,
    options,
    collapse,
    custom_icons,
    new_tag_outline,
    custom_frame_tint,
    answer_inset_with_icons,
    help,
    multiple_privacy,
    blocked_help,
    xsmall,
    small,
    medium,
    large,
    page_description,
    page_description_position,
    headings,
    disable_icons,
    read_accessibility,
    read_content,
    read_animation,
    read_account,
);
