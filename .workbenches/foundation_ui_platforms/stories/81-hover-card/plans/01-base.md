# HoverCard — base behavior plan

The earlier plan records approval on 15 December 2026. These corrections await review. Product work stays paused.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

Check the default 600 and 300 millisecond delays. Check cancellation at 300 milliseconds on Slow.
Check the last millisecond before each opening and closing deadline. Move into the card before dismissal.
[Kit light capture](../../../design/explorer-review/reference/light/33-hovercard.jpg) · [Measurements](../checks/04-acceptance/visuals.md) · [Cases](../checks/04-acceptance/gallery.feature)


1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The pointer opens a documentation card.
3. I move from the link into its card. Verify that the card stays open during the crossing.
4. Prepare the second case. The slow trigger is idle.
5. I leave a slow trigger before its opening delay expires. Verify that no card appears after the delay.
6. Check the Base showcase. The gpui-base preview is open. I move into the preview. Verify that the description remains available.
Read the public state and action count after each step. Use no theme.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Keep the trigger and its delayed preview together in the public state transition.
2. Preserve this rule. The card owns its own scroll position.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.
