# DataTable — Base plan

The earlier plan records approval on 15 December 2026. This revision awaits review. Product implementation stays paused.

## Test plan

1. Set up this case. The ID column has rows with IDs 4 and 9.
2. Sort that column in descending order.
3. Verify the result. ID 9 appears before ID 4.


Give record 4 and record 9 different prices. Check both prices after sorting twice.
Keep identifier sorting at the delegate boundary. The gallery uses Symbol for descending order.

[Light Kit image](../../../design/explorer-review/reference/light/20-datatable.jpg) · [Dark Kit image](../../../design/explorer-review/reference/dark/20-datatable.jpg)

## Implementation plan

Use a headless fixture. Exercise the supported operation and read the resulting state.
Record the scenario evidence against [the feature](../features/01-base.md).
