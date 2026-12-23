# Tree — Base plan

The [owner decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers this audited component.
Use the [Kit image](../../../design/explorer-review/reference/light/83-tree.jpg) and [section measurements](../checks/04-acceptance/visuals.md).
Distinguish matching names by path. Verify that diagnostic commands preserve the clipboard.

## Test plan

1. Load the [browser rows](../features/03-story.md#scenarios). Expand src at index 3.
2. Select mod.rs at index 5. Check the path includes list while the visible parent stays src.
3. Click src. Check selection moves to index 3 and both children disappear.
4. Check an empty root list leaves Select Item without a target.

## Implementation plan

Keep identity separate from the label. Derive the index from visible rows. Preserve open descendants when a parent closes.

Record evidence against [the feature](../features/01-base.md).
