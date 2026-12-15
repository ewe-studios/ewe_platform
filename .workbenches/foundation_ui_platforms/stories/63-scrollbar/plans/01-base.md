# Scrollbar — Base plan

The owner approves this plan on 15 December 2026.

## Test plan

1. Set up this case. Both axes overflow and the vertical thumb is at the top.
2. Drag the vertical thumb to the end.
3. Verify the result. The last row appears and the horizontal offset stays fixed.


## Implementation plan

Use a headless fixture. Exercise the supported operation and read the resulting state.
Record the scenario evidence against [the feature](../features/01-base.md).
