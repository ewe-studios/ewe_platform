# HoverCard — proposed gallery acceptance plan

This proposal needs owner approval before implementation.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. Hover for documentation opened a card above the page.
3. I scroll inside the card. Verify that I can read the remaining documentation without moving the parent page.
4. Prepare the second case. The slow trigger is idle.
5. I leave a slow trigger before its opening delay expires. Verify that no card appears after the delay.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Compose the HoverCard example with named targets. Use the same actions on each supported host.
2. Preserve this rule. The card owns its own scroll position.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 33-hovercard](../../../design/explorer-review/reference/light/33-hovercard.jpg)
