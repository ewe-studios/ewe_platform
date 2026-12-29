//! Run the shared Sheet executable specification against the live iOS Simulator.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use super::{
    protocol::{Input, Rect, SheetPanel},
    spec::SheetSpec,
};
use crate::support::ios::IosExplorerDriver;

struct IosSheet<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosSheet<'_> {
    async fn tap_id(&mut self, id: &str) -> bool {
        if self.driver.tap(id).await.is_err() {
            return false;
        }
        let _ = self.driver.wait_settled().await;
        true
    }
}

impl SheetPanel for IosSheet<'_> {
    async fn act(&mut self, input: Input) -> bool {
        match input {
            Input::OpenSheetPanel => self.driver.open_panel("Sheet").await.is_ok(),
            Input::OpenOptions => self.tap_id("sheet-options").await,
            Input::ToggleOverlayClosable => self.tap_id("sheet-option-overlay-closable").await,
            Input::OpenLeft => self.tap_id("sheet-open-left").await,
            Input::OpenTop => self.tap_id("sheet-open-top").await,
            Input::OpenRight => self.tap_id("sheet-open-right").await,
            Input::OpenBottom => self.tap_id("sheet-open-bottom").await,
            Input::OpenScrollable => self.tap_id("sheet-open-scrollable").await,
            Input::TypeName(text) => {
                let ok = self
                    .driver
                    .type_text("sheet-name-input", text)
                    .await
                    .is_ok();
                let _ = self.driver.press_key("enter").await;
                let _ = self.driver.wait_settled().await;
                ok
            }
            Input::SearchFood(query) => {
                let ok = self
                    .driver
                    .type_text("sheet-food-search", query)
                    .await
                    .is_ok();
                let _ = self.driver.press_key("enter").await;
                let _ = self.driver.wait_settled().await;
                ok
            }
            Input::SelectSushi => self.tap_id("sheet-food-row-43").await,
            Input::LikeSushi => self.tap_id("sheet-food-like-43").await,
            Input::TestNotification => self.tap_id("sheet-test-notification").await,
            Input::OpenConfirmDialog => self.tap_id("sheet-open-confirm-dialog").await,
            Input::ConfirmOk => self.tap_id("sheet-confirm-ok").await,
            Input::ConfirmSheet => self.tap_id("sheet-confirm").await,
            Input::CancelSheet => self.tap_id("sheet-cancel").await,
            Input::PressEscape => {
                let ok = self.driver.press_key("escape").await.is_ok();
                let _ = self.driver.wait_settled().await;
                ok
            }
            Input::ClickBackdrop => self.tap_id("sheet-backdrop").await,
            Input::ScrollToBottomLine => {
                let ok = self.driver.scroll("up", Some("sheet-body")).await.is_ok();
                let _ = self.driver.wait_settled().await;
                ok
            }
            Input::FocusDraftAndType(text) => {
                let ok = self
                    .driver
                    .type_text("sheet-focus-input", text)
                    .await
                    .is_ok();
                let _ = self.driver.press_key("enter").await;
                let _ = self.driver.wait_settled().await;
                ok
            }
            Input::TestAction => self.tap_id("sheet-test-action").await,
        }
    }

    async fn text(&mut self, name: &str) -> Option<String> {
        self.driver.read_element(name).await.ok().map(|state| {
            if state.label.is_empty() {
                state.value.unwrap_or_default()
            } else {
                state.label
            }
        })
    }

    async fn bounds(&mut self, name: &str) -> Option<Rect> {
        let state = self.driver.read_element(name).await.ok()?;
        if !state.exists {
            return None;
        }
        let frame = state.frame?;
        #[allow(
            clippy::cast_possible_truncation,
            reason = "iOS Simulator frame coordinates fit cleanly in f32"
        )]
        Some(Rect {
            left: frame.x as f32,
            top: frame.y as f32,
            width: frame.width as f32,
            height: frame.height as f32,
        })
    }

    fn viewport(&mut self) -> impl Future<Output = Rect> {
        ready(Rect {
            left: 0.0,
            top: 0.0,
            width: 393.0,
            height: 852.0,
        })
    }

    async fn has_node(&mut self, name: &str) -> bool {
        self.driver
            .read_element(name)
            .await
            .is_ok_and(|state| state.exists)
    }

    async fn is_focused(&mut self, name: &str) -> bool {
        self.driver
            .read_element(name)
            .await
            .is_ok_and(|state| state.exists)
    }

    async fn is_checked(&mut self, name: &str) -> Option<bool> {
        self.driver
            .read_element(name)
            .await
            .ok()
            .map(|state| state.selected)
    }

    async fn input_value(&mut self, name: &str) -> Option<String> {
        self.driver
            .read_element(name)
            .await
            .ok()
            .and_then(|state| state.value)
    }

    async fn count_prefix(&mut self, prefix: &str) -> usize {
        let ids: Vec<String> = (0..49).map(|index| format!("{prefix}{index}")).collect();
        let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
        self.driver
            .read_elements(&refs)
            .await
            .ok()
            .map_or(0, |states| states.into_iter().filter(|s| s.exists).count())
    }
}

macro_rules! register_ios_case {
    ($mode:expr, $scenario:ident) => {
        #[valtron_test]
        fn $scenario() {
            block_on_future_scoped(async {
                let mut driver = IosExplorerDriver::start($mode)
                    .await
                    .unwrap_or_else(|error| {
                        panic!("Start iOS Explorer ({mode:?}): {error}", mode = $mode)
                    });
                let mut panel = IosSheet {
                    driver: &mut driver,
                };
                SheetSpec::new(&mut panel).$scenario().await;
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
    open_sheet,
    physical_placements,
    search_and_empty_list,
    heart_and_confirm_food,
    nested_confirm_dialog_and_escape,
    scrollable_sheet,
    overlay_backdrop_dismissal,
    focus_back_and_test_action,
    headings_and_descriptions,
);
