# Resizable — Story plan

Status: proposed.

## Test plan

1. Set up this case. The Programmatic Resize example has a 100 pixel left pane.
2. Choose “Reset left → 200”.
3. Verify the result. The left pane returns to 200 pixels.
4. Set up the second case. The Programmatic Resize example has a right pane.
5. Choose “Compact right → 80”.
6. Verify the result. The right pane measures 80 pixels.
7. Check that resizing the left pane preserves both pane names.

## Implementation plan

Open the example by its name. Use its visible controls and record each result.
Record the scenario evidence against [the feature](../features/03-story.md).

- [Reference image 57-resizable](../../../design/explorer-review/reference/light/57-resizable.jpg)
