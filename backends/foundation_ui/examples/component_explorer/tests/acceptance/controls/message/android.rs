//! Run the shared Message executable specification on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use super::{
    protocol::{Input, MessagePanel, Rect},
    spec::MessageSpec,
};
use crate::support::android::AndroidExplorerDriver;

struct AndroidMessage {
    driver: AndroidExplorerDriver,
    clipboard_seed: Option<String>,
}

impl AndroidMessage {
    fn launch(mode: VisualRenderMode) -> Self {
        let driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        Self {
            driver,
            clipboard_seed: None,
        }
    }

    fn ensure_visible(&self, name: &str) -> bool {
        if self.driver.is_visible(name).unwrap_or(false) {
            return true;
        }
        self.driver.scroll_to(name).is_ok()
    }
}

impl MessagePanel for AndroidMessage {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenMessage => self.driver.open_component("Message").is_ok(),
            Input::Click(name) => {
                if !self.ensure_visible(name) {
                    false
                } else if self.driver.tap(name).is_ok() {
                    let _ = self.driver.wait_for_settled();
                    true
                } else {
                    false
                }
            }
            Input::Focus(name) => {
                if !self.ensure_visible(name) {
                    false
                } else if self.driver.tap(name).is_ok() {
                    let _ = self.driver.wait_for_settled();
                    true
                } else {
                    false
                }
            }
            Input::Hover(name) => {
                if !self.ensure_visible(name) {
                    false
                } else if self.driver.tap(name).is_ok() {
                    let _ = self.driver.wait_for_settled();
                    true
                } else {
                    false
                }
            }
            Input::PressKey(key) => {
                let code = match key {
                    "tab" => "KEYCODE_TAB",
                    "enter" => "KEYCODE_ENTER",
                    other => other,
                };
                let ok = self.driver.press_key(code).is_ok();
                let _ = self.driver.wait_for_settled();
                ok
            }
            Input::SeedClipboard(text) => {
                self.clipboard_seed = Some(text.to_owned());
                true
            }
        };
        ready(ok)
    }

    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        let _ = self.ensure_visible(name);
        ready(
            self.driver
                .text(name)
                .ok()
                .flatten()
                .map(|value| value.trim().to_owned()),
        )
    }

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        let _ = self.ensure_visible(name);
        #[allow(
            clippy::cast_precision_loss,
            reason = "Android screen pixel coordinates fit cleanly in f32"
        )]
        ready(self.driver.bounds(name).ok().flatten().map(|b| Rect {
            left: b.left as f32,
            top: b.top as f32,
            height: b.height() as f32,
        }))
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.ensure_visible(name))
    }

    fn focused(&mut self) -> impl Future<Output = Option<String>> {
        let live = self.driver.dump_hierarchy().ok().and_then(|tree| {
            tree.nodes
                .into_iter()
                .find(|node| node.focused && !node.resource_id.is_empty())
                .map(|node| {
                    node.resource_id
                        .rsplit('/')
                        .next()
                        .unwrap_or(&node.resource_id)
                        .to_owned()
                })
        });
        ready(live)
    }

    fn clipboard(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.clipboard_seed.clone())
    }

    fn link_requests(&mut self) -> impl Future<Output = Vec<String>> {
        ready(Vec::new())
    }

    fn action_count(&mut self) -> impl Future<Output = usize> {
        ready(0)
    }

    fn surface_error(&mut self) -> impl Future<Output = Option<String>> {
        ready(None)
    }
}

macro_rules! register_android_case {
    ($mode:expr, $scenario:ident) => {
        #[valtron_test]
        fn $scenario() {
            block_on_future_scoped(async {
                let mut panel = AndroidMessage::launch($mode);
                MessageSpec::new(&mut panel).$scenario().await;
                panel
                    .driver
                    .close()
                    .expect("Close Android Component Explorer after Message scenario");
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
    open_message,
    compare_the_sender_slots,
    read_the_support_message,
    tab_copy_to_like,
    tab_like_to_save,
    tab_save_to_retry,
    enter_on_copy_message,
    enter_on_like_message,
    enter_on_save_message,
    inspect_its_footer,
    read_the_two_messages,
    press_enter_on_open,
    read_the_assistant_response,
    press_enter_on_like_this_response,
    read_group_and_custom_style,
    compare_the_visible_headings_and_descriptions,
    activate_its_retry_action,
    click_its_retry_action,
    action_tooltips_show_on_hover,
    read_imessage_bubbles,
    read_android_messages_bubbles,
);
