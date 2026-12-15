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
cargo test --locked --offline --profile uat -p foundation_ui_native \
  --features desktop-headless-tests --test desktop_language collection_catalog
```

- Drag an activity scrollbar to the bottom. Check the last row. Scroll by wheel and use Home and End.
- Press End in a wide horizontal viewport. Check that only the horizontal position changes.
- Drag the bottom bar of a wide viewport. Move the bars to the top and left. Check the same offset and row order.
- Drag the moved top and left bars. Check that each moves only its own axis.
- Drag and press End when the activity fits. Check that the position stays fixed.
- Expand a named folder by key. Move past a locked entry and select the file. Collapse and reopen the folder.
- Select a named table row. Click the sort header. Load more by key and keep the same selected row.

- Scroll a DataTable to the loaded end. Check one append and the retained selected row.
- Activate List Go To. Check the measured target row inside the viewport.
- Invoke the Tree context menu with Shift-F10. The Rename action targets the selected file.
- Select a numbered page in a 50-page result. Check ten visible pages and zero actions in the disabled sample.
- Measure the grouped Status header. Check the same cell associations in plain and bordered tables.
- Select VirtualList row 50. Go to Top, return, and move to row 51.

See the [collection catalog](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/05-inspect/catalog.md) and [issue #2373](https://github.com/ewe-studios/ewe_platform/issues/2373), and [issue #2380](https://github.com/ewe-studios/ewe_platform/issues/2380).

See the [scrollbar placement issue](https://github.com/ewe-studios/ewe_platform/issues/2391).
