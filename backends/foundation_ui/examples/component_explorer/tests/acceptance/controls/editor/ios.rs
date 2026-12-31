//! Run live iOS acceptance checks for the Editor panel in both render modes.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use crate::support::ios::IosExplorerDriver;

async fn verify_editor_on_ios(mode: VisualRenderMode) {
    let mut driver = IosExplorerDriver::start(mode)
        .await
        .unwrap_or_else(|e| panic!("Launch iOS explorer ({}): {e}", mode.slug()));
    driver
        .open_panel("Editor")
        .await
        .unwrap_or_else(|e| panic!("Open Editor on iOS ({}): {e}", mode.slug()));
    assert!(driver
        .wait_for_element("editor-content", "editor content appears", |s| s.exists)
        .await
        .is_ok());
    assert!(driver.tap("editor-decorations").await.is_ok());
    assert!(driver
        .wait_for_element(
            "editor-decoration-content",
            "editor decoration content appears",
            |s| s.exists,
        )
        .await
        .is_ok());
    driver.finish().await.expect("Finish iOS Explorer session");
}

#[valtron_test]
fn editor_ios_on_device() {
    block_on_future_scoped(verify_editor_on_ios(VisualRenderMode::OnDevice));
}

#[valtron_test]
fn editor_ios_server_rendered() {
    block_on_future_scoped(verify_editor_on_ios(VisualRenderMode::ServerRendered));
}
