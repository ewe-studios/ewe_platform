//! Run the shared Sheet executable specification on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use super::{
    protocol::{Input, Rect, SheetPanel},
    spec::SheetSpec,
};
use crate::support::android::AndroidExplorerDriver;

struct AndroidSheet {
    driver: AndroidExplorerDriver,
}

impl AndroidSheet {
    fn launch(mode: VisualRenderMode) -> Self {
        let driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        Self { driver }
    }

    fn tap_id(&self, id: &str) -> bool {
        let _ = self.driver.scroll_to(id);
        if self.driver.tap(id).is_err() {
            return false;
        }
        let _ = self.driver.wait_for_settled();
        true
    }
}

impl SheetPanel for AndroidSheet {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenSheetPanel => self.driver.open_component("Sheet").is_ok(),
            Input::OpenOptions => self.tap_id("sheet-options"),
            Input::ToggleOverlayClosable => self.tap_id("sheet-option-overlay-closable"),
            Input::OpenLeft => self.tap_id("sheet-open-left"),
            Input::OpenTop => self.tap_id("sheet-open-top"),
            Input::OpenRight => self.tap_id("sheet-open-right"),
            Input::OpenBottom => self.tap_id("sheet-open-bottom"),
            Input::OpenScrollable => self.tap_id("sheet-open-scrollable"),
            Input::TypeName(text) => {
                let _ = self.driver.scroll_to("sheet-name-input");
                let ok = self.driver.type_text("sheet-name-input", text).is_ok();
                let _ = self.driver.press_key("KEYCODE_ENTER");
                let _ = self.driver.wait_for_settled();
                ok
            }
            Input::SearchFood(query) => {
                let _ = self.driver.scroll_to("sheet-food-search");
                let _ = self.driver.clear_text("sheet-food-search");
                let ok = self.driver.type_text("sheet-food-search", query).is_ok();
                let _ = self.driver.press_key("KEYCODE_ENTER");
                let _ = self.driver.wait_for_settled();
                ok
            }
            Input::SelectSushi => self.tap_id("sheet-food-row-43"),
            Input::LikeSushi => self.tap_id("sheet-food-like-43"),
            Input::TestNotification => self.tap_id("sheet-test-notification"),
            Input::OpenConfirmDialog => self.tap_id("sheet-open-confirm-dialog"),
            Input::ConfirmOk => self.tap_id("sheet-confirm-ok"),
            Input::ConfirmSheet => self.tap_id("sheet-confirm"),
            Input::CancelSheet => self.tap_id("sheet-cancel"),
            Input::PressEscape => {
                let ok = self.driver.press_back().is_ok();
                let _ = self.driver.wait_for_settled();
                ok
            }
            Input::ClickBackdrop => {
                if let Ok(Some(panel)) = self.driver.bounds("sheet-panel") {
                    let x = if panel.left > 40 {
                        20
                    } else {
                        panel.right + 20
                    };
                    let y = panel.top + 120;
                    let ok = self.driver.ui().tap_point(x, y).is_ok();
                    let _ = self.driver.wait_for_settled();
                    ok
                } else {
                    self.tap_id("ewe-modal-backdrop")
                }
            }
            Input::ScrollToBottomLine => {
                let ok = self.driver.scroll_to("sheet-scroll-line-150").is_ok();
                let _ = self.driver.wait_for_settled();
                ok
            }
            Input::FocusDraftAndType(text) => {
                let _ = self.driver.scroll_to("sheet-focus-input");
                let ok = self.driver.type_text("sheet-focus-input", text).is_ok();
                let _ = self.driver.press_key("KEYCODE_ENTER");
                let _ = self.driver.wait_for_settled();
                ok
            }
            Input::TestAction => self.tap_id("sheet-test-action"),
        };
        ready(ok)
    }

    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(
            self.driver
                .text(name)
                .ok()
                .flatten()
                .map(|value| value.trim().to_owned()),
        )
    }

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        #[allow(
            clippy::cast_precision_loss,
            reason = "Android screen pixel coordinates fit cleanly in f32"
        )]
        ready(self.driver.bounds(name).ok().flatten().map(|b| Rect {
            left: b.left as f32,
            top: b.top as f32,
            width: b.width() as f32,
            height: b.height() as f32,
        }))
    }

    fn viewport(&mut self) -> impl Future<Output = Rect> {
        #[allow(
            clippy::cast_precision_loss,
            reason = "Android screen pixel coordinates fit cleanly in f32"
        )]
        let rect = self
            .driver
            .dump_hierarchy()
            .ok()
            .and_then(|tree| tree.viewport_bounds())
            .map_or(
                Rect {
                    left: 0.0,
                    top: 0.0,
                    width: 1080.0,
                    height: 2400.0,
                },
                |b| Rect {
                    left: b.left as f32,
                    top: b.top as f32,
                    width: b.width() as f32,
                    height: b.height() as f32,
                },
            );
        ready(rect)
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.driver.is_visible(name).unwrap_or(false))
    }

    fn is_focused(&mut self, name: &str) -> impl Future<Output = bool> {
        let focused = self
            .driver
            .node(name)
            .ok()
            .flatten()
            .is_some_and(|node| node.focused);
        ready(focused)
    }

    fn is_checked(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        let checked = self
            .driver
            .node(name)
            .ok()
            .flatten()
            .map(|node| node.checked || node.selected);
        ready(checked)
    }

    fn input_value(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.driver.text(name).ok().flatten())
    }

    fn count_prefix(&mut self, prefix: &str) -> impl Future<Output = usize> {
        let count = self.driver.dump_hierarchy().ok().map_or(0, |tree| {
            tree.nodes
                .iter()
                .filter(|node| {
                    node.is_visible()
                        && node
                            .resource_id
                            .rsplit('/')
                            .next()
                            .is_some_and(|id| id.starts_with(prefix))
                })
                .count()
        });
        ready(count)
    }

    fn enforces_desktop_px(&self) -> bool {
        false
    }

    fn supports_focus_restore(&self) -> bool {
        false
    }
}

macro_rules! register_android_case {
    ($mode:expr, $scenario:ident) => {
        #[valtron_test]
        fn $scenario() {
            block_on_future_scoped(async {
                let mut panel = AndroidSheet::launch($mode);
                SheetSpec::new(&mut panel).$scenario().await;
                panel
                    .driver
                    .close()
                    .expect("Close Android Component Explorer after Sheet scenario");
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
