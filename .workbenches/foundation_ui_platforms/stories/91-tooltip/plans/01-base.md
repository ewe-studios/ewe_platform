# Tooltip — base behavior plan

The earlier plan records approval on 15 December 2026. Implementation remains paused for these revisions.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. A hint belongs to the first of two controls.
3. I move to the second control during the grace period. Verify that only the second hint remains.
4. Prepare the second case. I remove the trigger before its delay expires.
5. The removed trigger reaches its delayed opening time. Verify that no orphan hint appears.
6. Check the Base showcase. The command hint is visible. I leave its trigger. Verify that the hint closes and the trigger keeps the name Command menu.
Read the public state and action count after each step. Use no theme.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Keep the trigger and its pending hint together in the public state transition.
2. Preserve this rule. A hint requires a live trigger.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Boundary checks

Use a controlled clock. Check Default at 499 and 500 milliseconds. Check Slow at 999 and 1000 milliseconds.
Move directly from Immediate to Slow. Check that only the Slow text appears without advancing time.
Remove the trigger at 499 milliseconds. Advance past its deadline. Reject any delayed hint.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.
