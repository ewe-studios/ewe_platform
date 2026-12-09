//! Produce the application frames used by the Hello acceptance cases.

use foundation_context::Ctx;
use foundation_ui_native::{EventInput, NativeCore, NativePlatform};
use foundation_ui_runtime::action::ActionRegistry;

#[path = "app/application.rs"]
pub(crate) mod application;
pub(crate) use application::hello_theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HelloSurface {
    Browser,
    Native(NativePlatform),
}

pub(super) async fn define(platform: NativePlatform) -> Vec<u8> {
    render(platform, application::embedded_action()).await
}

async fn render(platform: NativePlatform, (ctx, actions): (Ctx, ActionRegistry)) -> Vec<u8> {
    NativeCore::builder(platform, ctx, actions)
        .build()
        .trigger("host:show_hello".into(), EventInput::receiving_view())
        .await
        .expect("run the native shared view action")
        .expect("the shared view action returns a native frame")
}
