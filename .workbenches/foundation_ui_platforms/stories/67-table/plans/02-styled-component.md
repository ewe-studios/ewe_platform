# Table — Styled component plan

The [owner decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers this audited component.
Use the [Kit image](../../../design/explorer-review/reference/light/74-table.jpg) and [section measurements](../checks/04-acceptance/visuals.md).
Check the requested Invoice widths of 150 and 100 pixels separately from the visible spacing of 100 pixels.

## Test plan

1. Set up this case. An invoice has a right-aligned amount and a payment method with an explicit line break.
2. Display INV004 in the bordered table.
3. Verify the result. The amount remains aligned with other amounts and the border encloses the cells.

## Implementation plan

Render the configured variant. Compare the visible result in light and dark themes.
Record the scenario evidence against [the feature](../features/02-styled-component.md).

- [Kit visual references](../research/01-source.md#reference-images)

Compare [the light capture](../checks/04-acceptance/visuals.md) at Medium. Check the dark theme separately against theme roles.
Check the two payment lines, outline colors, stripe recovery and right edges. Reject clipped dates and shifted amounts.
