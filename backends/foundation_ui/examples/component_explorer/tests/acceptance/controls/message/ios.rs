//! Run the shared Message executable specification against the live iOS Simulator.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use super::{
    protocol::{Input, MessagePanel, Rect},
    spec::MessageSpec,
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;
const FOCUSABLE_IDS: [&str; 6] = [
    "msg-action-copy",
    "msg-action-like",
    "msg-action-save",
    "msg-action-retry",
    "msg-att-open",
    "msg-multi-like",
];

struct IosMessage<'a> {
    driver: &'a mut IosExplorerDriver,
    clipboard_seed: Option<String>,
}

impl IosMessage<'_> {
    async fn scroll_to_element(&mut self, id: &str) -> bool {
        if let Ok(state) = self.driver.read_element(id).await {
            if state.exists && state.hittable {
                return true;
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let _ = self.driver.scroll("up", None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if state.exists && state.hittable {
                    return true;
                }
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let _ = self.driver.scroll("down", None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if state.exists && state.hittable {
                    return true;
                }
            }
        }
        false
    }
}

impl MessagePanel for IosMessage<'_> {
    async fn act(&mut self, input: Input) -> bool {
        match input {
            Input::OpenMessage => self.driver.open_panel("Message").await.is_ok(),
            Input::Click(name) | Input::Focus(name) | Input::Hover(name) => {
                if !self.scroll_to_element(name).await {
                    return false;
                }
                let ok = self.driver.tap(name).await.is_ok();
                let _ = self.driver.wait_settled().await;
                ok
            }
            Input::PressKey(key) => {
                let ok = self.driver.press_key(key).await.is_ok();
                let _ = self.driver.wait_settled().await;
                ok
            }
            Input::SeedClipboard(text) => {
                self.clipboard_seed = Some(text.to_owned());
                true
            }
        }
    }

    async fn text(&mut self, name: &str) -> Option<String> {
        let _ = self.scroll_to_element(name).await;
        self.driver.read_element(name).await.ok().and_then(|state| {
            if !state.exists {
                return None;
            }
            if let Some(value) = state.value.filter(|value| !value.is_empty()) {
                Some(value)
            } else {
                Some(state.label)
            }
        })
    }

    async fn bounds(&mut self, name: &str) -> Option<Rect> {
        let _ = self.scroll_to_element(name).await;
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
            height: frame.height as f32,
        })
    }

    async fn has_node(&mut self, name: &str) -> bool {
        self.scroll_to_element(name).await
    }

    async fn focused(&mut self) -> Option<String> {
        self.driver
            .read_elements(&FOCUSABLE_IDS)
            .await
            .ok()
            .and_then(|states| {
                states
                    .into_iter()
                    .find(|state| state.exists && state.selected)
                    .map(|state| state.id)
            })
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
                let mut panel = IosMessage {
                    driver: &mut driver,
                    clipboard_seed: None,
                };
                MessageSpec::new(&mut panel).$scenario().await;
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
