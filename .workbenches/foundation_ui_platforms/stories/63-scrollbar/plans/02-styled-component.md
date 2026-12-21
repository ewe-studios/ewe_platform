# Scrollbar — Styled component plan

The previous plan records approval on 15 December 2026. This revision awaits review. Product work stays paused.

## Test plan

1. Set up this case. A two-axis view has overflowing content.
2. Display the matching thumb on each axis.
3. Verify the result. Each thumb appears on its own track and represents its own offset.

## Implementation plan

Render the configured variant. Compare the visible result in light and dark themes.
Record the scenario evidence against [the feature](../features/02-styled-component.md).

- [Kit visual references](../research/01-source.md#reference-images)

## Additional checks

Measure the frame, row pitch and thumb travel. Compare all four placements. Check Short without a vertical thumb.
Use the [Kit measurements and states](../checks/04-acceptance/visuals.md).
