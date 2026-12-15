---
id: desktop-layout-gestures
trigger: workbench
scope: named desktop layout and menu input
---

# Check desktop layout and menu input

Use the assigned worktree and its configured Cargo storage.

```sh
cargo test --locked --offline --profile uat -p foundation_ui \
  --features components --test ui_base desktop_layout
cargo test --locked --offline --profile uat -p foundation_ui_native \
  --features desktop-headless-tests --test desktop_visual_components
```

Use the GPUI simulated platform for pointer and keyboard input.
Check the committed model, named action count, focus, and accessible divider value.

- Move a dock panel to a named split. Restore the saved layout and reopen a closed group.
- Reject a grid move to an occupied cell. Commit one valid move. Lock editing and repeat.
- Drag a divider below its minimum. Check the preview, one commit, and the End key.
- Mount a fixed pane in wide and narrow viewports. Check that it keeps the same width.
- Open a nested menu by key. Dismiss it and check focus. Invoke Search in the menu and by shortcut.

See the [workspace catalog](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/catalog.md) and the [settings catalog](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/02-choose/catalog.md).
