# Plan for Checkbox behavior

The [20 December decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) approves desktop implementation after the [Kit audit](../../../checks/explorer-coverage/kit-audit.md).
The earlier pause in [issue 2595](https://github.com/ewe-studios/ewe_platform/issues/2595) predates this approval.

Review the [light image](../../../design/explorer-review/reference/light/14-checkbox.jpg), [dark image](../../../design/explorer-review/reference/dark/14-checkbox.jpg) and [measurements](../checks/04-acceptance/visuals.md).
Use the pinned [Kit source](../research/01-source.md) and the [acceptance checklist](../../../checks/acceptance-rework/check.md).
Record a failing example before each correction.

## Desktop checks for issue 2595

1. Check all eight file transitions through the public behavior contract. Start each case with its stated file set.
2. Apply All files only to README.md, Cargo.toml and main.rs in the desktop example.
3. Check the mixed, clear and selected parent after each child action. A repeated checked request preserves selection.
4. Keep Notes and Photos independent in the application preview. Check disabled input and accepted change counts separately.

## Implementation

- Set up the fixture so only README.md is checked among README.md, Cargo.toml and main.rs.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that all three files and All files become checked.

## Test

- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that all three files and All files become checked.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

Compare [light](../../../design/explorer-review/reference/light/14-checkbox.jpg) and [dark](../../../design/explorer-review/reference/dark/14-checkbox.jpg) against the [visual checks](../checks/04-acceptance/visuals.md).
Check all eight file transitions. Verify each child and the parent after each action. Reject disabled input without a change.
