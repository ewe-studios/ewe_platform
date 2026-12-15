# LayoutDirection — Styled component plan

Status: proposed.

## Test plan

1. Set up this case. Logical start padding and a forward chevron follow the current direction.
2. Change from left-to-right to right-to-left.
3. Verify the result. Start padding moves to the right and the chevron points left.


## Implementation plan

Render the configured variant. Compare the visible result in light and dark themes.
Record the scenario evidence against [the feature](../features/02-styled-component.md).

- [Reference image 40-layout-direction](../../../design/explorer-review/reference/light/40-layout-direction.jpg)
