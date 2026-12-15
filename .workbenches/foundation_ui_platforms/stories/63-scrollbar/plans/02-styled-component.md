# Scrollbar — Styled component plan

Status: proposed.

## Test plan

1. Set up this case. A two-axis view has overflowing content.
2. Display the matching thumb on each axis.
3. Verify the result. Each thumb appears on its own track and represents its own offset.

## Implementation plan

Render the configured variant. Compare the visible result in light and dark themes.
Record the scenario evidence against [the feature](../features/02-styled-component.md).

- [Kit visual references](../research/01-source.md#reference-images)
