# Tree — Styled component plan

The previous plan records approval on 15 December 2026. This revision remains proposed. Product work stays paused.

## Test plan

1. Compare [the light frame and rows](../checks/04-acceptance/visuals.md) with the [Kit image](../../../design/explorer-review/reference/light/83-tree.jpg).
2. Expand src. Verify a 16-pixel indent and the change from Folder to FolderOpen.
3. Select tree.rs. Move focus away. Check the File symbol and selection remain while the ring clears.
4. Repeat with the dark theme. Record the missing dark reference separately.

## Implementation plan

Keep row width fixed across depths. Apply indentation inside the row. Clip scrolling content inside the frame.

Record evidence against [the feature](../features/02-styled-component.md).
