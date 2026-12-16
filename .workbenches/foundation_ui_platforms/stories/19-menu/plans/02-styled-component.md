# Plan for Styled Menu

The original plan records approval on 15 December 2026. These corrections await review.

## Implementation

- Set up the fixture so enabled actions appear beside the disabled Delete Permanently row.
- Use the public control interface to perform the action in the [scenario](../features/02-styled-component.md).
- Expose the result for inspection so the check can confirm that the disabled row is visually distinct and cannot take activation.

## Test

- Start with a fresh fixture and confirm the starting state.
- Inspect the themed view in light and dark themes at wide and narrow widths.
- Verify that the disabled row is visually distinct and cannot take activation.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)

Compare the enabled danger color with plain Rename and disabled Delete Permanently.
Try keyboard and pointer activation. Preserve the previous report.
The [closed light image](../../../design/explorer-review/reference/light/43-menu.jpg) shows trigger placement only.
Use the Kit source for open menus.
