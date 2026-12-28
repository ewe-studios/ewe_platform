# Tree — Styled component plan

The [owner decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers this audited component.
Use the [Kit image](../../../design/explorer-review/reference/light/83-tree.jpg) and [section measurements](../checks/04-acceptance/visuals.md).
Distinguish matching names by path. Verify that diagnostic commands preserve the clipboard.

## Test plan

1. Compare [the light frame and rows](../checks/04-acceptance/visuals.md) with the [Kit image](../../../design/explorer-review/reference/light/83-tree.jpg).
2. Expand src. Verify a 16-pixel indent and the change from Folder to FolderOpen.
3. Select tree.rs. Move focus away. Check the File symbol and selection remain while the ring clears.
4. Repeat with the dark theme. Record the missing dark reference separately.

## Implementation plan

Keep row width fixed across depths. Apply indentation inside the row. Clip scrolling content inside the frame.

Record evidence against [the feature](../features/02-styled-component.md).
