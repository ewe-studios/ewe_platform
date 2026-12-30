//! Run live iOS acceptance checks for the `EditorDiff` panel in both render modes.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use crate::support::ios::IosExplorerDriver;

async fn verify_editor_diff_on_ios(mode: VisualRenderMode) {
    let mut driver = IosExplorerDriver::start(mode)
        .await
        .unwrap_or_else(|e| panic!("Launch iOS explorer ({}): {e}", mode.slug()));
    driver
        .open_panel("Editor Diff")
        .await
        .unwrap_or_else(|e| panic!("Open Editor Diff on iOS ({}): {e}", mode.slug()));
    assert!(driver
        .wait_for_element(
            "editor-diff-revision-comparison",
            "editor diff comparison appears",
            |s| s.exists,
        )
        .await
        .is_ok());
    assert!(driver.tap("editor-diff-options").await.is_ok());
    assert!(driver
        .wait_for_element(
            "editor-diff-gutters-left",
            "editor diff gutters option appears",
            |s| s.exists,
        )
        .await
        .is_ok());
    assert!(driver.tap("editor-diff-gutters-left").await.is_ok());
    let _ = driver.wait_settled().await;
    driver.finish().await.expect("Finish iOS Explorer session");
}

#[valtron_test]
fn editor_diff_ios_on_device() {
    block_on_future_scoped(verify_editor_diff_on_ios(VisualRenderMode::OnDevice));
}

#[valtron_test]
fn editor_diff_ios_server_rendered() {
    block_on_future_scoped(verify_editor_diff_on_ios(VisualRenderMode::ServerRendered));
}
