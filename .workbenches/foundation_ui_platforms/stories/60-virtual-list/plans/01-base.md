# VirtualList — Base plan

The earlier plan records approval on 15 December 2026. These corrections await review. Product work remains paused.

## Test plan

1. Set up this case. The virtual list contains 5000 rows of height 30 pixels with four pixels between rows.
2. Request row 50.
3. Verify the result. The visible range includes row 50 and excludes row 1.


## Implementation plan

Use a headless fixture. Exercise the supported operation and read the resulting state.
Record the scenario evidence against [the feature](../features/01-base.md).

Use the [Kit measurements and five grid states](../checks/04-acceptance/visuals.md) and [17 gallery examples](../checks/04-acceptance/gallery.feature).
Start at Bottom before requesting row 50. The reported interval excludes its upper bound.
