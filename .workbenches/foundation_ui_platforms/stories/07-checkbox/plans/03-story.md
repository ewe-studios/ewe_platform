# Plan for Checkbox gallery example

The [20 December decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) approves desktop implementation after the [Kit audit](../../../checks/explorer-coverage/kit-audit.md).
The earlier pause in [issue 2595](https://github.com/ewe-studios/ewe_platform/issues/2595) predates this approval.

Review the [light image](../../../design/explorer-review/reference/light/14-checkbox.jpg), [dark image](../../../design/explorer-review/reference/dark/14-checkbox.jpg) and [measurements](../checks/04-acceptance/visuals.md).
Use the pinned [Kit source](../research/01-source.md) and the [acceptance checklist](../../../checks/acceptance-rework/check.md).
Record a failing example before each correction.

## Desktop checks for issue 2595

1. Use one desktop driver for setup, visible card activation, input, measurements and typed observations.
2. Register asynchronous cases in the host. Keep each scenario to named Given, When and Then calls.
3. Save observations during Given and When. Compare saved values in read-only Then steps.
4. Run all 29 [gallery examples](../features/03-story.md#scenarios) and both additional examples in Local and signed Server modes.
5. Check five frames, twelve boxes, six heading pairs and one Size menu. Compare both images at 1141 × 1399.
6. Check each of the four sizes, a single checked menu entry, keyboard order and selection after resizing.
7. Test help, the final wrapped word and the separate terms link. Count accepted events independently of final values.
8. Preserve the preview, locked value, reset and Settings return workflows outside the five Kit frames.
9. Verify signed requests, repeated checked values and stable control identity. Keep the browser and mobile workflows intact.

## Implementation

- Set up the fixture so Product updates is clear and Remember this device is checked.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that Product updates becomes checked with one action and Remember this device remains checked.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes where supported.
- Verify that Product updates becomes checked with one action and Remember this device remains checked.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

Compare [light](../../../design/explorer-review/reference/light/14-checkbox.jpg) and [dark](../../../design/explorer-review/reference/dark/14-checkbox.jpg) against the [visual checks](../checks/04-acceptance/visuals.md).
Run the [gallery cases](../features/03-story.md#scenarios) in Local and in-process Server modes. Compare all five sections in order. Check keyboard focus, help clicks, the last line and the separate link. Reject changes to unrelated options.
