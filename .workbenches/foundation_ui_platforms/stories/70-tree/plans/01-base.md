# Tree — Base plan

The previous plan records approval on 15 December 2026. This revision remains proposed. Product work stays paused.

## Test plan

1. Load the [browser rows](../checks/04-acceptance/gallery.feature). Expand src at index 3.
2. Select mod.rs at index 5. Check the path includes list while the visible parent stays src.
3. Click src. Check selection moves to index 3 and both children disappear.
4. Check an empty root list leaves Select Item without a target.

## Implementation plan

Keep identity separate from the label. Derive the index from visible rows. Preserve open descendants when a parent closes.

Record evidence against [the feature](../features/01-base.md).
