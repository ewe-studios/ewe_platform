# Tooltip — gallery acceptance plan

The owner approves this revision on 20 December 2026 for pull request 2673.
Implement the gallery examples in Local and signed Server modes.
Keep the existing checks. Compare the rendered examples with the following Kit captures.

- [Light Kit capture](../../../design/explorer-review/reference/light/82-tooltip.jpg)

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The tip on Remove me is visible.
3. I remove its trigger. Verify that the tip disappears and the next control can receive focus.
4. Prepare the second case. I remove the trigger before its delay expires.
5. The removed trigger reaches its delayed opening time. Verify that no orphan hint appears.

Run the same example in Local and in-process Server modes. Verify signed Server delivery and action counts separately.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Compose the Tooltip example with named targets. Use the same actions on each supported host.
2. Preserve this rule. A hint requires a live trigger.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Gallery checks

Run the [21 cases](../features/03-story.md#scenarios) in order with fresh Local and in-process Server fixtures.
Compare the [nine groups](../checks/04-acceptance/visuals.md) before scrolling.
Reject a stale popup, a second active hint, or a clipboard write on hover.
Click Copy. Check the exact greeting and the two second icon change.
Scroll to Remove me. Test removal before and after opening. Restore the trigger and open a fresh warning.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit visual references](../research/01-source.md#reference-images)
