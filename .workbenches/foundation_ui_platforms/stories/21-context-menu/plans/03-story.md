# Plan for Context Menu gallery example

The owner approves this plan on 15 December 2026.

## Implementation

- Set up the fixture so the context menu for area 1 is open.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that the area 1 menu closes and emits no action.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes where supported.
- Verify that the area 1 menu closes and emits no action.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Shared menu comparison

Use the [feature](../features/03-story.md) and [Kit source](../research/01-source.md).
The [Menu image](../../../design/explorer-review/reference/light/43-menu.jpg) shows the triggers. Use the source for open states.
Press Escape in the first region. Check that the menu closes without an action.
Open Settings, More, Even More and Deepest. Choose Leaf 2. Check the exact message in the feature.
Open each lower region separately and check that neither offers Settings.
Record separate local and signed server results.
Keep setup, input and measurements in the driver. Use explicit Given, When and Then steps.
