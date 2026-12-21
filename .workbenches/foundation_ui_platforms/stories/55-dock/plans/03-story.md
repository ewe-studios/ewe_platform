# Dock — Story plan

The original plan records approval on 15 December 2026. The revised checks await review.
Product implementation remains paused.

## Test plan

1. Set up this case. The saved dock layout has Preview beside Editor and Preview has moved.
2. Choose Restore layout.
3. Verify the result. Preview returns to its saved position.
4. Set up the second case. I have not saved a layout in the current gallery session.
5. Inspect Restore layout.
6. Verify the result. Restore layout is disabled.
7. Lock the layout before attempting to move a pane.

## Additional checks

Run all 19 cases in both delivery modes. Compare the five active bodies and two inactive tabs.
Save a resized arrangement. Change its selections and grouping. Restore the saved arrangement.
Check each menu mark and verify its effect independently. Reject a reset to the initial layout.

Use the [Kit image](../../../design/explorer-review/reference/light/25-dock.jpg) and [section measurements](../checks/04-acceptance/visuals.md).

## Implementation plan

Open the example by its name. Use its visible controls and record each result.
Record the scenario evidence against [the feature](../features/03-story.md).

- [Kit visual references](../research/01-source.md#reference-images)
