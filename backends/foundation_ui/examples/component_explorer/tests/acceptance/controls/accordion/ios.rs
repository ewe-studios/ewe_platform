//! Run the shared Accordion executable specification against the live iOS Simulator.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    dsl::Steps,
    protocol::{Panel, Rect},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;
const MAX_VIEWPORT_HEIGHT: f64 = 860.0;

struct IosAccordion<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosAccordion<'_> {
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

    async fn scroll_to_element(&mut self, id: &str) -> bool {
        if let Ok(state) = self.driver.read_element(id).await {
            if Self::is_visible_element(&state) {
                return true;
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let direction = match self.driver.read_element(id).await {
                Ok(state) if Self::is_visible_element(&state) => return true,
                Ok(state) if state.exists && state.frame.is_some_and(|frame| frame.y < 0.0) => {
                    "down"
                }
                _ => "up",
            };
            let _ = self.driver.scroll(direction, None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_visible_element(&state) {
                    return true;
                }
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let _ = self.driver.scroll("down", None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_visible_element(&state) {
                    return true;
                }
            }
        }
        false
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

    async fn quick_read(&mut self, id: &str) -> Option<IosElementState> {
        let state = self.driver.read_element(id).await.ok()?;
        if !state.exists {
            if Self::is_optional_absent(id) {
                return None;
            }
            let _ = self.scroll_to_element(id).await;
            return self
                .driver
                .read_element(id)
                .await
                .ok()
                .filter(|updated| updated.exists);
        }
        if !Self::is_visible_element(&state) {
            let _ = self.scroll_to_element(id).await;
            return self
                .driver
                .read_element(id)
                .await
                .ok()
                .filter(|updated| updated.exists);
        }
        Some(state)
    }
}

impl Panel for IosAccordion<'_> {
    async fn click(&mut self, name: &str) {
        assert!(
            self.scroll_to_element(name).await,
            "Find iOS element {name}"
        );
        if let Ok(state) = self.driver.read_element(name).await {
            if state.exists && state.enabled {
                self.driver
                    .tap(name)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {name}: {error}"));
                let _ = self
                    .driver
                    .wait_for_element("application", "settle", |s| s.exists)
                    .await;
                let _ = self.driver.wait_settled().await;
            }
        }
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

    async fn focus(&mut self, name: &str) -> bool {
        if !self.scroll_to_element(name).await {
            return false;
        }
        self.driver
            .read_element(name)
            .await
            .is_ok_and(|state| state.exists && state.enabled && state.hittable)
    }

    async fn key(&mut self, key: &str) {
        let _ = self.driver.press_key(key).await;
        let _ = self.driver.wait_settled().await;
    }

    fn focused(&mut self) -> impl std::future::Future<Output = Option<String>> {
        // IosElementState does not report keyboard focus; never synthesize local focus state.
        std::future::ready(None)
    }

    async fn text(&mut self, name: &str) -> Option<String> {
        let state = self.quick_read(name).await?;
        let text = if state.label.trim().is_empty() {
            state.value.unwrap_or_default()
        } else {
            state.label
        };
        let trimmed = text.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    }

    fn image(&self, _name: &str) -> impl Future<Output = Option<String>> {
        ready(None)
    }

    async fn bounds(&mut self, name: &str) -> Option<Rect> {
        let state = self.quick_read(name).await?;
        let frame = state.frame?;
        if frame.width <= 0.0 || frame.height <= 0.0 {
            return None;
        }
        #[allow(
            clippy::cast_possible_truncation,
            reason = "iOS element frame points fit cleanly in f32"
        )]
        Some(Rect {
            x: frame.x as f32,
            y: frame.y as f32,
            width: frame.width as f32,
            height: frame.height as f32,
        })
    }

    fn expanded(&mut self, _name: &str) -> impl Future<Output = Option<bool>> {
        ready(None)
    }

    async fn selected(&mut self, name: &str) -> Option<bool> {
        if !self.scroll_to_element(name).await {
            return None;
        }
        let state = self.driver.read_element(name).await.ok()?;
        if !state.exists {
            return None;
        }
        Some(state.selected || state.label.contains('✓'))
    }

    async fn checked(&mut self, name: &str) -> Option<bool> {
        if !self.scroll_to_element(name).await {
            return None;
        }
        let state = self.driver.read_element(name).await.ok()?;
        if !state.exists {
            return None;
        }
        if state.selected {
            return Some(true);
        }
        match state.value.as_deref() {
            Some("1" | "true" | "on") => Some(true),
            _ => Some(false),
        }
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

macro_rules! register_ios_case {
    ($mode:expr, $scenario:ident) => {
        #[valtron_test]
        fn $scenario() {
            block_on_future_scoped(async {
                let mut driver = IosExplorerDriver::start($mode)
                    .await
                    .unwrap_or_else(|error| panic!("Start iOS Explorer ({:?}): {error}", $mode));
                driver
                    .open_panel("Accordion")
                    .await
                    .expect("Open Accordion panel on iOS");
                let panel = IosAccordion {
                    driver: &mut driver,
                };
                Steps(panel).$scenario().await;
                driver.finish().await.expect("Finish iOS Explorer session");
            });
        }
    };
}

macro_rules! register_ios_modes {
    ($($scenario:ident),+ $(,)?) => {
        mod server_rendered {
            use super::*;

            $(register_ios_case!(VisualRenderMode::ServerRendered, $scenario);)+
        }

        mod on_device {
            use super::*;

            $(register_ios_case!(VisualRenderMode::OnDevice, $scenario);)+
        }
    };
}

register_ios_modes!(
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
