# LayoutDirection — Styled component plan

The owner approves this plan on 15 December 2026.

## Test plan

1. Set up this case. Logical start padding and a forward chevron follow the current direction.
2. Change from left-to-right to right-to-left.
3. Verify the result. Start padding moves to the right and the chevron points left.

## Implementation plan

Render the configured variant. Compare the visible result in light and dark themes.
Record the scenario evidence against [the feature](../features/02-styled-component.md).

- [Kit visual references](../research/01-source.md#reference-images)
