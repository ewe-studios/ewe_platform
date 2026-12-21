# Separator — Styled component plan

The earlier plan records approval on 15 December 2026. This revision awaits review. Product work remains paused.

## Test plan

1. Set up this case. A horizontal separator has the label With Label.
2. Render it next to the dashed variant.
3. Verify the result. The labels remain readable and the line patterns differ.

## Implementation plan

Render the configured variant. Compare the visible result in light and dark themes.
Record the scenario evidence against [the feature](../features/02-styled-component.md).

- [Kit visual references](../research/01-source.md#reference-images)

Check the [image and source measurements](../checks/04-acceptance/visuals.md) in both directions.
Check each label mask and the four-pixel dash with a two-pixel gap.
Only the light theme has a Kit image.
