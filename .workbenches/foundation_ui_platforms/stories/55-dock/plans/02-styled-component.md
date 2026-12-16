# Dock — Styled component plan

The original plan records approval on 15 December 2026. The revised checks await review.
Product implementation remains paused.

## Test plan

1. Set up this case. The bottom dock contains Terminal and Problems.
2. Collapse the bottom dock.
3. Verify the result. The content retracts and the bottom tab strip stays available.

## Additional checks

Measure the five groups and three edge icons. Compare the bottom strip before and after collapse.
Clear its visibility option and verify that the center gains height. Reopen Terminal.
Compare Auto and Tab bar. Verify all six eligible Close icons and reject Close on Editor.

Use the [Kit image](../../../design/explorer-review/reference/light/25-dock.jpg) and [section measurements](../checks/04-acceptance/visuals.md).

## Implementation plan

Render the configured variant. Compare the visible result in light and dark themes.
Record the scenario evidence against [the feature](../features/02-styled-component.md).

- [Kit visual references](../research/01-source.md#reference-images)
