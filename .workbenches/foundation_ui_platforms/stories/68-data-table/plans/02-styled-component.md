# DataTable — Styled component plan

Status: proposed.

## Test plan

1. Set up this case. A table has pinned columns and striped body rows.
2. Scroll the center columns horizontally.
3. Verify the result. The pinned columns stay visible and each stripe still follows its row.


## Implementation plan

Render the configured variant. Compare the visible result in light and dark themes.
Record the scenario evidence against [the feature](../features/02-styled-component.md).

- [Reference image 20-datatable](../../../design/explorer-review/reference/light/20-datatable.jpg)
