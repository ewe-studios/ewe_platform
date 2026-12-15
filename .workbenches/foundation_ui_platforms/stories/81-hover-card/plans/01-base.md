# HoverCard — proposed base behavior plan

This proposal needs owner approval before implementation.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The pointer opens a documentation card.
3. I move from the link into its card. Verify that the card stays open during the crossing.
4. Prepare the second case. The slow trigger is idle.
5. I leave a slow trigger before its opening delay expires. Verify that no card appears after the delay.
6. Check the Base showcase. The gpui-base preview is open. I move into the preview. Verify that the description remains available.
Read the public state and action count after each step. Use no theme.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Keep the trigger and its delayed preview together in the public state transition.
2. Preserve this rule. The card owns its own scroll position.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.
