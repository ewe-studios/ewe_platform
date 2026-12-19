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

## Check Find in read-only Code

1. Open Options and select Readonly.
2. Open Find. Enter `progress` with both filters off.
3. Check the count of 1/8. Compare the active and muted highlights on line 2.
4. Press Shift+Return. Check the count of 8/8. Press Return to go back to 1/8.
5. Select Aa to match the case. Check the count of 1/6.
6. Enter `prog`. Select Whole Word. Check the count of 0/0 and the dim arrows.
7. Press Escape. Fold and expand line 4. Try to replace `progress` on line 5.
8. Check that the document stays unchanged.

## Check Decorations

Compare the [Decorations image](../../design/explorer-review/reference/states/kit-editor-decorations.png) with the running example.

1. Check the two change marks beside Italic and Underline. Check the deletion mark before Fill.
2. Compare the three marks at the right edge. They use 60 percent opacity.
3. Check the fill and all four edges of the frame. Each starts after the label and the space.
4. Insert a line above Added. The line colors and gutter icons must move with the text.
5. Delete the Added prefix. Check that the green background and plus sign disappear.

## Check the gutter icons on macOS

Compare the [native Decorations capture](editor-captures/decorations-macos.png) with the [light reference](../../design/explorer-review/reference/states/kit-editor-decorations.png).
The native capture uses the dark theme and two pixels per point.

| Line | Icon | Native width and height in pixels | Reference width and height in pixels |
| --- | --- | --- | --- |
| 10 | Green plus | 16 × 16 | 8 × 8 |
| 11 | Red minus | 18 × 2 | 8 × 2 |
| 12 | Filled cyan star | 22 × 22 | 12 × 10 |

The centers have a common horizontal position and 20 points of vertical separation.
The shapes, order and spacing match. The two themes use different colors.
