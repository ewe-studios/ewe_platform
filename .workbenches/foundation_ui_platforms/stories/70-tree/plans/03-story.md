# Tree — Story plan

The [owner decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers this audited component.

## Test plan

1. Run all [16 examples](../features/03-story.md#scenarios) locally and through the in-process server.
2. Use the browser sample for file actions. Use the captured repository for the Mac list.
3. Compare [the Kit image](../../../design/explorer-review/reference/light/83-tree.jpg) with the [visual checks](../checks/04-acceptance/visuals.md).
4. Follow the [desktop case map](../checks/04-acceptance/check.md). Check the open submenu before choosing either command.
5. Check command logs and clipboard values separately from visible selection.

## Implementation plan

Load the directory before choosing a root. Exclude ignored paths and .git. Sort folders first and then sort labels within each group.
Use the fixed browser hierarchy on the web. Keep the full path for mod.rs.
Show one section with one tree. Route Enter and menu actions to the selected entry. Keep commands diagnostic.

Record evidence against [the feature](../features/03-story.md).

## Desktop comparison

The document sample omits the source hierarchy.
Compare the [Kit page](../../../design/explorer-review/reference/light/83-tree.jpg) and [section measurements](../checks/04-acceptance/visuals.md).
Use the [audit](../../../checks/explorer-coverage/kit-audit.md) and [gallery examples](../features/03-story.md#scenarios).

1. Expand crates and src. Verify folder order, indentation and the selected path for tree.rs.
2. Check Enter, Copy Name and Copy Path. Keep “Before” on the clipboard after both diagnostic commands.
3. Collapse the parent and check descendant visibility. Distinguish matching file names by path.
4. Check random selection against top-level entries. Use controlled input for repeatable tests.
5. Start each case with a visible gallery. Use named targets and check local and signed server views.
6. Keep setup, input and measurements in the driver. Compare observations only in explicit Then steps.
7. Record the result of each example. Keep missing platform evidence open.
