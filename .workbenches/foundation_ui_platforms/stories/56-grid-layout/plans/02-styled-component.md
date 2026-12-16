# GridLayout — Styled component plan

This revision is proposed. Product implementation remains paused.

## Test plan

1. Set up this case. Dashboard shows seven tiles across twelve columns.
2. Switch One column on.
3. Verify the result. All seven tiles fill one column in reading order without resize grips.

## Implementation plan

Measure the twelve-column and six-column grids. Check six upper grips and four lower grips.
Disable editing and check both drag and resize. Restore the wide layout after One column.
Compare the light image. Record the missing dark reference.
Record the scenario evidence against [the feature](../features/02-styled-component.md).

- [Kit visual references](../research/01-source.md#reference-images)

[Light reference](../../../design/explorer-review/reference/light/31-gridlayout.jpg) · [Measurements](../checks/04-acceptance/visuals.md) · [Cases](../checks/04-acceptance/gallery.feature)
