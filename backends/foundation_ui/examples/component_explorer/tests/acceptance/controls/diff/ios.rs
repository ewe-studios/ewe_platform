//! Run the shared Diff executable specification on iOS Simulator in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use super::{
    protocol::{DiffPanel, Input, Rect},
    spec::DiffSpec,
};
use crate::support::ios::IosExplorerDriver;

struct IosDiff<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosDiff<'_> {
    async fn tap_id(&mut self, id: &str) -> bool {
        if self.driver.tap(id).await.is_err() {
            return false;
        }
        let _ = self.driver.wait_settled().await;
        true
    }
}

impl DiffPanel for IosDiff<'_> {
    async fn act(&mut self, input: Input) -> bool {
        match input {
            Input::OpenDiff => self.driver.open_panel("Diff").await.is_ok(),
            Input::Activate(id) | Input::Focus(id) | Input::Hover(id) => self.tap_id(id).await,
            Input::TypeSearch(query) => {
                let ok = self.driver.type_text("diff-search", query).await.is_ok();
                let _ = self.driver.press_key("enter").await;
                let _ = self.driver.wait_settled().await;
                ok
            }
            Input::PressKey(key) => {
                let ok = self.driver.press_key(key).await.is_ok();
                let _ = self.driver.wait_settled().await;
                ok
            }
            Input::SelectRange(start_id, end_id) => {
                self.tap_id(start_id).await && self.tap_id(end_id).await
            }
            Input::ToggleTheme => self.tap_id("theme-toggle").await,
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

    fn placeholder(&mut self, _name: &str) -> impl Future<Output = Option<String>> {
        ready(None)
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

    async fn has_node(&mut self, name: &str) -> bool {
        self.driver
            .read_element(name)
            .await
            .is_ok_and(|state| state.exists)
    }

    async fn enabled(&mut self, name: &str) -> Option<bool> {
        self.driver
            .read_element(name)
            .await
            .ok()
            .filter(|state| state.exists)
            .map(|state| state.enabled)
    }

    async fn selected(&mut self, name: &str) -> Option<bool> {
        self.driver
            .read_element(name)
            .await
            .ok()
            .filter(|state| state.exists)
            .map(|state| state.selected)
    }

    async fn checked(&mut self, name: &str) -> Option<bool> {
        self.driver
            .read_element(name)
            .await
            .ok()
            .filter(|state| state.exists)
            .map(|state| state.selected)
    }

    async fn has_class(&mut self, name: &str, _class: &str) -> bool {
        self.driver
            .read_element(name)
            .await
            .is_ok_and(|state| state.exists)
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

async fn verify_diff_on_ios(mode: VisualRenderMode) {
    let mut driver = IosExplorerDriver::start(mode)
        .await
        .unwrap_or_else(|error| panic!("Launch iOS explorer ({}): {error}", mode.slug()));
    let mut panel = IosDiff {
        driver: &mut driver,
    };
    let mut spec = DiffSpec::new(&mut panel);
    spec.page_title_and_description().await;
    spec.retry_patch_shows_the_old_and_new_lines_and_review()
        .await;
    driver.finish().await.expect("Finish iOS Explorer session");
}

#[valtron_test]
fn diff_ios_on_device() {
    block_on_future_scoped(verify_diff_on_ios(VisualRenderMode::OnDevice));
}

#[valtron_test]
fn diff_ios_server_rendered() {
    block_on_future_scoped(verify_diff_on_ios(VisualRenderMode::ServerRendered));
}
