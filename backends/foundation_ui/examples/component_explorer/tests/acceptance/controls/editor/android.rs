//! Run live Android acceptance checks for the Editor panel in both render modes.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::inspect::visual::VisualRenderMode;

use crate::support::android::AndroidExplorerDriver;

fn run_editor_android(mode: VisualRenderMode) {
    let mut driver = AndroidExplorerDriver::launch(mode)
        .unwrap_or_else(|e| panic!("Launch Android explorer ({}): {e}", mode.slug()));
    driver
        .open_component("Editor")
        .unwrap_or_else(|e| panic!("Open Editor on Android ({}): {e}", mode.slug()));
    assert!(driver.bounds("editor-content").ok().flatten().is_some());
    driver
        .scroll_until_visible("editor-decorations")
        .unwrap_or_else(|e| panic!("Scroll to editor-decorations ({}): {e}", mode.slug()));
    driver
        .tap("editor-decorations")
        .unwrap_or_else(|e| panic!("Tap editor-decorations ({}): {e}", mode.slug()));
    let _ = driver.wait_for_settled();
    assert!(driver
        .bounds("editor-decoration-content")
        .ok()
        .flatten()
        .is_some());
    driver
        .scroll_until_visible("editor-completions")
        .unwrap_or_else(|e| panic!("Scroll to editor-completions ({}): {e}", mode.slug()));
    driver
        .tap("editor-completions")
        .unwrap_or_else(|e| panic!("Tap editor-completions ({}): {e}", mode.slug()));
    let _ = driver.wait_for_settled();
    assert!(driver
        .bounds("editor-completion-content")
        .ok()
        .flatten()
        .is_some());
    driver
        .close()
        .expect("Close Android Component Explorer after Editor scenario");
}

mod server_rendered {
    use super::*;

    #[valtron_test]
    fn editor_android() {
        run_editor_android(VisualRenderMode::ServerRendered);
    }
}

mod on_device {
    use super::*;

    #[valtron_test]
    fn editor_android() {
        run_editor_android(VisualRenderMode::OnDevice);
    }
}
