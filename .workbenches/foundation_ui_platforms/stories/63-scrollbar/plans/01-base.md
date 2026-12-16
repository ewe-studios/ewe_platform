# Scrollbar — Base plan

The previous plan records approval on 15 December 2026. This revision awaits review. Product work stays paused.

## Test plan

1. Set up this case. Both axes overflow and the vertical thumb is at the top.
2. Drag the vertical thumb to the end.
3. Verify the result. The last row appears and the horizontal offset stays fixed.


## Implementation plan

Use a headless fixture. Exercise the supported operation and read the resulting state.
Record the scenario evidence against [the feature](../features/01-base.md).

## Additional checks

Check both offsets before and after each drag. Try to move past each end. Check Short with five rows.
Use the [Kit measurements and states](../checks/04-acceptance/visuals.md).
