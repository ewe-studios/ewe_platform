# Tree — Story plan

The previous plan records approval on 15 December 2026. This revision remains proposed. Product work stays paused.

## Test plan

1. Run all [16 examples](../checks/04-acceptance/gallery.feature) locally and through the in-process server.
2. Use the browser sample for file actions. Use the captured repository for the Mac list.
3. Compare [the Kit image](../../../design/explorer-review/reference/light/83-tree.jpg) with the [visual checks](../checks/04-acceptance/visuals.md).
4. Follow the [desktop case map](../checks/04-acceptance/check.md). Check the open submenu before choosing either command.
5. Check command logs and clipboard values separately from visible selection.

## Implementation plan

Load the directory before choosing a root. Exclude ignored paths and .git. Sort folders first and then sort labels within each group.
Use the fixed browser hierarchy on the web. Keep the full path for mod.rs.
Show one section with one tree. Route Enter and menu actions to the selected entry. Keep commands diagnostic.

Record evidence against [the feature](../features/03-story.md).
