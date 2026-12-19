# Check the desktop Editor

Use [Story 33](../../stories/33-editor/STORY.md) and the [reference image](../../design/explorer-review/reference/light/28-editor.jpg).
The caret marks the position for the next character. The gutter contains line numbers and fold controls.

1. Open Components and select Editor. Check that Code fills the available width.
2. Click the gutter at line 9. Check that lines 9 and 11 remain visible.
3. Expand the block. Scroll down and back up.
4. Drag across `72` on line 10. Copy the selection. Check that it contains both digits and nothing else.
5. Type `84`. Check the caret after the second digit. Compare the rest of the document.
6. Open Options. Change the font size.
7. Return focus to Code. Undo the edit. Check for `72` and the new font size.
8. Check the [read-only comparison](editor-diff.md) separately.

## Run the checks

Run these commands from the worktree root. The desktop tests use Local and in-process Server modes.
The signed session tests check the actions and the documents that the server sends.

```sh
cargo test --locked -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- editor::desktop:: editor_integration::
cargo test --locked -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- editor_diff::desktop:: editor_diff_integration::
cargo test --locked -p component_explorer --test integration server_sessions::editors
```

## Native window on macOS

The [Code capture](editor-captures/code-macos.png) shows the desktop window at 1078 points.
The native window uses the dark theme. The reference uses the light theme.
Check the editor width, tabs, line numbers and source in this capture.
Use the pointer test to check selection, editing and undo.
