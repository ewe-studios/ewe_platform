//! Verify single-click, double-click, and triple-click selection in the desktop code editor.

use foundation_core::valtron::valtron_test;
use foundation_ui::components::{Textarea, editor::CODE_EDITOR_CLASS, messages::EDITOR_CLASS};
use foundation_ui_native::desktop::{HeadlessDesktop, px, size};
use foundation_ui_runtime::html;

use super::mount;

fn copy_shortcut() -> &'static str {
    if cfg!(target_os = "macos") {
        "cmd-c"
    } else {
        "ctrl-c"
    }
}

#[valtron_test]
async fn code_editor_supports_single_double_and_triple_click_selection() {
    let source =
        "fn retry_delay(attempt: u32) -> u64 {\n    let base_delay = 100;\n    base_delay * 2\n}";
    let classes = format!("{EDITOR_CLASS} {CODE_EDITOR_CLASS} editor-code-surface");
    let editor = Textarea::new("editor-click-test", "Code editor")
        .with_change("host:visual_fixture_open_inbox")
        .with_rows(5)
        .with_utility_classes(classes)
        .render(source, true);
    let fixture = html! {
        <Stack width="560" height="220">
            {editor}
        </Stack>
    };
    let (_, view) = mount(fixture).await;
    let mut host = HeadlessDesktop::open(view, size(px(600.), px(260.)));
    assert!(host.focus_named("editor-click-test"));

    let word_offset = source.find("base_delay").expect("Find word offset") + 2;
    let point = host
        .editor_position("editor-click-test", word_offset)
        .expect("Measure word position");

    // Single click places a collapsed caret and copies nothing.
    host.seed_clipboard("sentinel");
    host.pointer_click(point);
    host.press_key(copy_shortcut());
    assert_eq!(host.clipboard_text().as_deref(), Some("sentinel"));

    // Double click selects the identifier under the pointer.
    host.pointer_double_click(point);
    host.press_key(copy_shortcut());
    assert_eq!(host.clipboard_text().as_deref(), Some("base_delay"));

    // Triple click selects the full source line under the pointer.
    host.pointer_triple_click(point);
    host.press_key(copy_shortcut());
    assert_eq!(
        host.clipboard_text().as_deref(),
        Some("    let base_delay = 100;")
    );
}
