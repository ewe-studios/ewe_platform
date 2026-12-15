# DataTable — Styled component plan

The owner approves this plan on 15 December 2026.

## Test plan

1. Set up this case. A table has pinned columns and striped body rows.
2. Scroll the center columns horizontally.
3. Verify the result. The pinned columns stay visible and each stripe still follows its row.

## Implementation plan

Render the configured variant. Compare the visible result in light and dark themes.
Record the scenario evidence against [the feature](../features/02-styled-component.md).

- [Kit visual references](../research/01-source.md#reference-images)
