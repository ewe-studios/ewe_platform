# DataTable — Styled component plan

The earlier plan records approval on 15 December 2026. This revision awaits review. Product implementation stays paused.

## Test plan

1. Set up this case. A table has pinned columns and striped body rows.
2. Scroll the center columns horizontally.
3. Verify the result. The pinned columns stay visible and each stripe still follows its row.

Compare the left widths of 60, 60, 180 and 100 with the [measured sections](../checks/04-acceptance/visuals.md).
Check the fixed right Price edge and the moving Volume column. Compare three consecutive rows before and after enabling stripes.

[Light Kit image](../../../design/explorer-review/reference/light/20-datatable.jpg) · [Dark Kit image](../../../design/explorer-review/reference/dark/20-datatable.jpg)

## Implementation plan

Render the configured variant. Compare the visible result in light and dark themes.
Record the scenario evidence against [the feature](../features/02-styled-component.md).

- [Kit visual references](../research/01-source.md#reference-images)
