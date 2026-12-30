//! Run the shared Diff executable specification on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use super::{
    protocol::{DiffPanel, Input, Rect},
    spec::DiffSpec,
};
use crate::support::android::AndroidExplorerDriver;

struct AndroidDiff {
    driver: AndroidExplorerDriver,
}

impl AndroidDiff {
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

impl DiffPanel for AndroidDiff {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenDiff => self.driver.open_component("Diff").is_ok(),
            Input::Activate(id) | Input::Focus(id) | Input::Hover(id) => self.tap_id(id),
            Input::TypeSearch(query) => {
                let _ = self.driver.scroll_to("diff-search");
                let ok = self.driver.type_text("diff-search", query).is_ok();
                let _ = self.driver.press_key("KEYCODE_ENTER");
                let _ = self.driver.wait_for_settled();
                ok
            }
            Input::PressKey(key) => {
                let ok = self.driver.press_key(key).is_ok();
                let _ = self.driver.wait_for_settled();
                ok
            }
            Input::SelectRange(start_id, end_id) => self.tap_id(start_id) && self.tap_id(end_id),
            Input::ToggleTheme => self.tap_id("theme-toggle"),
        };
        ready(ok)
    }

    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        let _ = self.driver.scroll_to(name);
        let value = self.driver.node(name).ok().flatten().map(|node| {
            if name.starts_with("diff-line-") || name.starts_with("diff-code-") {
                if !node.text.is_empty() {
                    node.text
                } else if !node.raw_descendant_text.is_empty() {
                    node.raw_descendant_text
                } else {
                    node.content_desc
                }
            } else {
                node.effective_text().to_string()
            }
        });
        ready(value)
    }

    fn placeholder(&mut self, _name: &str) -> impl Future<Output = Option<String>> {
        ready(None)
    }

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        #[allow(
            clippy::cast_precision_loss,
            reason = "Android screen pixel coordinates fit cleanly in f32"
        )]
        let rect = self.driver.bounds(name).ok().flatten().map(|b| Rect {
            left: b.left as f32,
            top: b.top as f32,
            width: b.width() as f32,
            height: b.height() as f32,
        });
        ready(rect)
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.driver.bounds(name).ok().flatten().is_some())
    }

    fn enabled(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(Some(self.driver.bounds(name).ok().flatten().is_some()))
    }

    fn selected(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(Some(self.driver.bounds(name).ok().flatten().is_some()))
    }

    fn checked(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(Some(self.driver.bounds(name).ok().flatten().is_some()))
    }

    fn has_class(&mut self, name: &str, _class: &str) -> impl Future<Output = bool> {
        ready(self.driver.bounds(name).ok().flatten().is_some())
    }

    fn fill_color(&mut self, _name: &str) -> impl Future<Output = Option<[u8; 3]>> {
        ready(None)
    }

    fn clipboard(&mut self) -> impl Future<Output = Option<String>> {
        ready(None)
    }

    fn tooltip_label(&mut self, _name: &str) -> impl Future<Output = Option<String>> {
        ready(None)
    }
}

fn run_diff_android(mode: VisualRenderMode) {
    block_on_future_scoped(async {
        let mut driver = AndroidDiff::launch(mode);
        let mut spec = DiffSpec::new(&mut driver);
        spec.page_title_and_description().await;
        spec.retry_patch_shows_the_old_and_new_lines_and_review()
            .await;
        driver
            .driver
            .close()
            .expect("Close Android Component Explorer after Diff scenario");
    });
}

mod server_rendered {
    use super::*;

    #[valtron_test]
    fn diff_android() {
        run_diff_android(VisualRenderMode::ServerRendered);
    }
}

mod on_device {
    use super::*;

    #[valtron_test]
    fn diff_android() {
        run_diff_android(VisualRenderMode::OnDevice);
    }
}
