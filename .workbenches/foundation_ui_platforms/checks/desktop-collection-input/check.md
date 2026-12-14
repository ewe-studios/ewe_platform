---
id: desktop-collection-input
trigger: workbench
scope: Desktop Scrollbar, Tree, and DataTable interaction
---

# Check desktop collection input

Use the assigned worktree and configured Cargo storage.

```sh
cargo test --locked --offline --profile uat -p foundation_ui_native \
  --features desktop-headless-tests --test desktop_language collection_input
```

- Drag an activity scrollbar to the bottom. Check the last row. Scroll by wheel and use Home and End.
- Press End in a wide horizontal viewport. Check that only the horizontal position changes.
- Drag and press End when the activity fits. Check that the position stays fixed.
- Expand a named folder by key. Move past a locked entry and select the file. Collapse and reopen the folder.
- Select a named table row. Click the sort header. Load more by key and keep the same selected row.

See the [collection catalog](../../stories/05-inspect/catalog.md) and [issue #2373](https://github.com/ewe-studios/ewe_platform/issues/2373).
