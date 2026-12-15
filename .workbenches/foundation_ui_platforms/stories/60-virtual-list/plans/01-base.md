# VirtualList — Base plan

The owner approves this plan on 15 December 2026.

## Test plan

1. Set up this case. The virtual list contains 1000 fixed-height rows.
2. Request row 50.
3. Verify the result. The visible range includes row 50 and excludes row 1.


## Implementation plan

Use a headless fixture. Exercise the supported operation and read the resulting state.
Record the scenario evidence against [the feature](../features/01-base.md).
