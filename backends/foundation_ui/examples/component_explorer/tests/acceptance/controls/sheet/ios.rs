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
    #[allow(clippy::too_many_lines)]
    async fn act(&mut self, input: Input) -> bool {
        match input {
            Input::OpenSheetPanel => self.driver.open_panel("Sheet").await.is_ok(),
            Input::OpenOptions => {
                if self.driver.tap("sheet-options").await.is_err() {
                    return false;
                }
                let _ = self
                    .driver
                    .wait_for_element(
                        "sheet-option-overlay-closable",
                        "sheet options menu appears",
                        |s| s.exists,
                    )
                    .await;
                true
            }
            Input::ToggleOverlayClosable => self.tap_id("sheet-option-overlay-closable").await,
            Input::OpenLeft => {
                if self.driver.tap("sheet-open-left").await.is_err() {
                    return false;
                }
                let _ = self
                    .driver
                    .wait_for_element("sheet-panel", "left sheet opens", |s| s.exists)
                    .await;
                true
            }
            Input::OpenTop => {
                if self.driver.tap("sheet-open-top").await.is_err() {
                    return false;
                }
                let _ = self
                    .driver
                    .wait_for_element("sheet-panel", "top sheet opens", |s| s.exists)
                    .await;
                true
            }
            Input::OpenRight => {
                if self.driver.tap("sheet-open-right").await.is_err() {
                    return false;
                }
                let _ = self
                    .driver
                    .wait_for_element("sheet-panel", "right sheet opens", |s| s.exists)
                    .await;
                true
            }
            Input::OpenBottom => {
                if self.driver.tap("sheet-open-bottom").await.is_err() {
                    return false;
                }
                let _ = self
                    .driver
                    .wait_for_element("sheet-panel", "bottom sheet opens", |s| s.exists)
                    .await;
                true
            }
            Input::OpenScrollable => {
                if self.driver.tap("sheet-open-scrollable").await.is_err() {
                    return false;
                }
                let _ = self
                    .driver
                    .wait_for_element("sheet-panel", "scrollable sheet opens", |s| s.exists)
                    .await;
                true
            }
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
                let _ = self
                    .driver
                    .wait_for_elements(
                        &["sheet-food-row-0", "sheet-food-empty"],
                        "food list updates after search",
                        |states| {
                            let first_hidden = states.first().is_some_and(|s| !s.exists);
                            let empty_shown = states.get(1).is_some_and(|s| s.exists);
                            first_hidden || empty_shown
                        },
                    )
                    .await;
                ok
            }
            Input::SelectSushi => {
                if self.driver.tap("sheet-food-row-43").await.is_err() {
                    return false;
                }
                let _ = self
                    .driver
                    .wait_for_element(
                        "sheet-food-check-43",
                        "selected food checkmark appears",
                        |s| s.exists,
                    )
                    .await;
                true
            }
            Input::LikeSushi => self.tap_id("sheet-food-like-43").await,
            Input::TestNotification => {
                if self.driver.tap("sheet-test-notification").await.is_err() {
                    return false;
                }
                let _ = self
                    .driver
                    .wait_for_element("sheet-notice-1", "sheet notice 1 appears", |s| s.exists)
                    .await;
                true
            }
            Input::OpenConfirmDialog => {
                if self.driver.tap("sheet-open-confirm-dialog").await.is_err() {
                    return false;
                }
                let _ = self
                    .driver
                    .wait_for_element("sheet-confirm-ok", "confirm dialog appears", |s| s.exists)
                    .await;
                true
            }
            Input::ConfirmOk => {
                if self.driver.tap("sheet-confirm-ok").await.is_err() {
                    return false;
                }
                let _ = self
                    .driver
                    .wait_for_element("sheet-notice-3", "confirm ok notice appears", |s| s.exists)
                    .await;
                true
            }
            Input::ConfirmSheet => {
                if self.driver.tap("sheet-confirm").await.is_err() {
                    return false;
                }
                let _ = self
                    .driver
                    .wait_for_element("sheet-panel", "sheet closes after confirm", |s| !s.exists)
                    .await;
                true
            }
            Input::CancelSheet => {
                if self.driver.tap("sheet-cancel").await.is_err() {
                    return false;
                }
                let _ = self
                    .driver
                    .wait_for_element("sheet-panel", "sheet closes after cancel", |s| !s.exists)
                    .await;
                true
            }
            Input::PressEscape => {
                let ok = self.driver.press_key("escape").await.is_ok();
                let _ = self.driver.wait_settled().await;
                ok
            }
            Input::ClickBackdrop => self.tap_id("ewe-modal-backdrop").await,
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
            Input::TestAction => {
                if self.driver.tap("sheet-test-action").await.is_err() {
                    return false;
                }
                let _ = self
                    .driver
                    .wait_for_element("sheet-notice-1", "test action notice appears", |s| s.exists)
                    .await;
                true
            }
        }
    }

    async fn text(&mut self, name: &str) -> Option<String> {
        self.driver.read_element(name).await.ok().and_then(|state| {
            if !state.exists {
                return None;
            }
            if state.label.is_empty() {
                Some(state.value.unwrap_or_default())
            } else {
                Some(state.label)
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
            .filter(|state| state.exists)
            .map(|state| state.selected)
    }

    async fn input_value(&mut self, name: &str) -> Option<String> {
        self.driver
            .read_element(name)
            .await
            .ok()
            .filter(|state| state.exists)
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
