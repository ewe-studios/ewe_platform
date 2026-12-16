# Resizable — Story plan

The prior plan records approval on 15 December 2026. This revision remains proposed. Product work stays paused.

## Test plan

1. Start with both outer panes at 200 pixels. Choose “Compact left → 100”.
2. Choose “Reset left → 200”.
3. Verify the result. The left pane returns to 200 pixels.
4. Set up the second case. The Programmatic Resize example has a right pane.
5. Choose “Compact right → 80”.
6. Verify the result. The right pane measures 100 pixels. Center gains 100 pixels.
7. Check that resizing the left pane preserves all three pane names.
8. Run the [20 cases](../checks/04-acceptance/check.md) in both modes. Compare the [four sections](../checks/04-acceptance/visuals.md).
9. Compare the [measured divider positions](../research/01-source.md#right-pane-minimum) before and after Reset right.

## Implementation plan

Open the example by its name. Use its visible controls and record each result.
Record the scenario evidence against [the feature](../features/03-story.md).

- [Kit visual references](../research/01-source.md#reference-images)
