# LayoutDirection — Styled component plan

The owner approves this plan on 15 December 2026.

These changes remain proposed. Product work stays on hold.

## Test plan

1. Measure the centered 560-pixel column, both 32-pixel inputs and the 16-pixel gap.
2. Compare the three tabs, switch row and action row in both directions.
3. Keep Search inside the leading edge. Use ChevronLeft for right-to-left and ChevronRight on return.
4. Compare the light capture. Record unavailable dark and reversed captures separately.

## Implementation plan

Render the configured variant. Compare the visible result in light and dark themes.
Record the scenario evidence against [the feature](../features/02-styled-component.md).

- [Kit visual references](../research/01-source.md#reference-images)

[Kit light image](../../../design/explorer-review/reference/light/40-layout-direction.jpg) · [Section measurements](../checks/04-acceptance/visuals.md)
