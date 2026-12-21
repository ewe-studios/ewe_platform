# Plan for Styled Checkbox

The [20 December decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) approves desktop implementation after the [Kit audit](../../../checks/explorer-coverage/kit-audit.md).
The earlier pause in [issue 2595](https://github.com/ewe-studios/ewe_platform/issues/2595) predates this approval.

Review the [light image](../../../design/explorer-review/reference/light/14-checkbox.jpg), [dark image](../../../design/explorer-review/reference/dark/14-checkbox.jpg) and [measurements](../checks/04-acceptance/visuals.md).
Use the pinned [Kit source](../research/01-source.md) and the [acceptance checklist](../../../checks/acceptance-rework/check.md).
Record a failing example before each correction.

## Desktop checks for issue 2595

1. Compare [Check](../../../design/kit-icons/check.svg) and [Minus](../../../design/kit-icons/minus.svg) with the pinned paths.
2. Check square sides of 12, 14, 16 and 18 points. Check icon sides of 8, 10, 12 and 14 points.
3. Check the one-point border, corners, first-line alignment and muted disabled values in both themes.
4. Check the incoming mark and the outgoing mark during the fade. Reduced motion shows the final state directly.
5. Verify focus and the accessible names and states, including mixed, disabled and the bare box. Preserve other native checkbox users.

## Implementation

- Set up the fixture so only one file is selected.
- Use the public control interface to perform the action in the [scenario](../features/02-styled-component.md).
- Expose the result for inspection so the check can confirm that it shows a mixed mark distinct from the check mark.

## Test

- Start with a fresh fixture and confirm the starting state.
- Inspect the themed view in light and dark themes at wide and narrow widths.
- Verify that it shows a mixed mark distinct from the check mark.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

[Kit visual references](../research/01-source.md#reference-images)

Compare [light](../../../design/explorer-review/reference/light/14-checkbox.jpg) and [dark](../../../design/explorer-review/reference/dark/14-checkbox.jpg) against the [visual checks](../checks/04-acceptance/visuals.md).
Measure every square at all four sizes. Check the two icon shapes, empty states, contrast and first-line alignment.
