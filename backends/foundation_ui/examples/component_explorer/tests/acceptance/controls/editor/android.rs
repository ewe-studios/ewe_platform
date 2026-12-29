//! Run live Android acceptance checks for the Editor panel in both render modes.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::inspect::visual::VisualRenderMode;

use crate::support::android::AndroidExplorerDriver;

#[valtron_test]
fn editor_android_on_device_and_server_rendered() {
    for mode in VisualRenderMode::ALL {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|e| panic!("Launch Android explorer ({}): {e}", mode.slug()));
        driver
            .open_component("Editor")
            .unwrap_or_else(|e| panic!("Open Editor on Android ({}): {e}", mode.slug()));
        assert!(driver.bounds("editor-content").ok().flatten().is_some());
        assert!(driver.tap("editor-decorations").is_ok());
        let _ = driver.wait_for_settled();
        assert!(driver
            .bounds("editor-decoration-content")
            .ok()
            .flatten()
            .is_some());
        assert!(driver.tap("editor-completions").is_ok());
        let _ = driver.wait_for_settled();
        assert!(driver
            .bounds("editor-completion-content")
            .ok()
            .flatten()
            .is_some());
    }
}
