# Plan for Pagination gallery example

The owner approves this revision on 20 December 2026 for pull request 2673.
Implement the gallery examples in Local and signed Server modes.
Keep the existing checks. Compare the rendered examples with the following Kit captures.

- [Light Kit capture](../../../design/explorer-review/reference/light/51-pagination.jpg)

## Implementation

- Set up the fixture so the Visible Pages example has page two selected.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that page one becomes current again and Previous shows disabled.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes where supported.
- Verify that page one becomes current again and Previous shows disabled.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Four independent examples

1. Open the [Kit layout](../checks/04-acceptance/visuals.md) at Medium with pages 5, 1, 3 and 4.
2. Run [all eleven cases](../features/03-story.md#scenarios) in Local and signed Server modes.
3. Compare each ordered range, heading, caption, icon, button position and enabled state after each action.
4. Reject extra items, repeated changes and changes in adjacent examples.
5. Check Small to Large after moving to pages 6, 50, 1 and 4.
6. Record [manual observations](../checks/04-acceptance/visuals.md#evidence-still-required) separately from automated results.

Continue from Large to XSmall and back to Medium. Check all four heights and page values after each change.
Follow the [edge sampling steps](../checks/04-acceptance/visuals.md#check-size-changes-and-selection-contrast) for active and disabled selections.
