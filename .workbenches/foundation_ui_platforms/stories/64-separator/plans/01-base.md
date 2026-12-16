# Separator — Base plan

The earlier plan records approval on 15 December 2026. This revision awaits review. Product work remains paused.

## Test plan

1. Set up this case. A region contains Before, a separator, and After.
2. Traverse its focusable elements.
3. Verify the result. Focus moves from Before to After without a stop at the separator.


## Implementation plan

Use a headless fixture. Exercise the supported operation and read the resulting state.
Record the scenario evidence against [the feature](../features/01-base.md).

Keep Before and After outside the gallery. Repeat traversal with both line patterns.
