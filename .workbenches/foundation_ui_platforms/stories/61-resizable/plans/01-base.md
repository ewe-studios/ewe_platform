# Resizable — Base plan

The owner approves this plan on 15 December 2026.

## Test plan

1. Set up this case. Two panes start at 200 pixels and the first has a 100 pixel minimum.
2. Drag the divider until the first pane would be smaller than its minimum.
3. Verify the result. The first pane stops at 100 pixels.


## Implementation plan

Use a headless fixture. Exercise the supported operation and read the resulting state.
Record the scenario evidence against [the feature](../features/01-base.md).
