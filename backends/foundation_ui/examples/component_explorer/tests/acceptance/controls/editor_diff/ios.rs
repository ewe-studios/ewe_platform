//! Run live iOS acceptance checks for the `EditorDiff` panel in both render modes.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use crate::support::ios::IosExplorerDriver;

#[valtron_test]
fn editor_diff_ios_on_device_and_server_rendered() {
    for mode in VisualRenderMode::ALL {
        block_on_future_scoped(async {
            let mut driver = IosExplorerDriver::start(mode)
                .await
                .unwrap_or_else(|e| panic!("Launch iOS explorer ({}): {e}", mode.slug()));
            driver
                .open_panel("Editor Diff")
                .await
                .unwrap_or_else(|e| panic!("Open Editor Diff on iOS ({}): {e}", mode.slug()));
            assert!(driver
                .read_element("editor-diff-revision-comparison")
                .await
                .is_ok());
            assert!(driver.tap("editor-diff-options").await.is_ok());
            let _ = driver.wait_settled().await;
            assert!(driver.tap("editor-diff-gutters-left").await.is_ok());
            let _ = driver.wait_settled().await;
        });
    }
}
