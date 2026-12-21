# Resizable — Base plan

The prior plan records approval on 15 December 2026. This revision remains proposed. Product work stays paused.

## Test plan

1. Set up this case. Two panes start at 200 pixels and the first has a 100 pixel minimum.
2. Drag the divider until the first pane would be smaller than its minimum.
3. Check widths of 100 and 300 pixels. Reject a change in their total.


## Implementation plan

Use a headless fixture. Exercise the supported operation and read the resulting state.
Record the scenario evidence against [the feature](../features/01-base.md).
