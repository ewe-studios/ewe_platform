//! Run live iOS acceptance checks for the Editor panel in both render modes.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use crate::support::ios::IosExplorerDriver;

#[valtron_test]
fn editor_ios_on_device_and_server_rendered() {
    for mode in VisualRenderMode::ALL {
        block_on_future_scoped(async {
            let mut driver = IosExplorerDriver::start(mode)
                .await
                .unwrap_or_else(|e| panic!("Launch iOS explorer ({}): {e}", mode.slug()));
            driver
                .open_panel("Editor")
                .await
                .unwrap_or_else(|e| panic!("Open Editor on iOS ({}): {e}", mode.slug()));
            assert!(driver.read_element("editor-content").await.is_ok());
            assert!(driver.tap("editor-decorations").await.is_ok());
            let _ = driver.wait_settled().await;
            assert!(driver
                .read_element("editor-decoration-content")
                .await
                .is_ok());
        });
    }
}
