# TouchSelection — proposed gallery acceptance plan

This proposal needs owner approval before implementation.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. I selected two words in the input by touch.
3. I choose Copy. Verify that the clipboard receives the final two words once.
4. Prepare the second case. I select two words by touch.
5. I scroll one handle out of view without dragging it. Verify that the range does not shrink.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Compose the TouchSelection example with named targets. Use the same actions on each supported host.
2. Preserve this rule. Scrolling never changes the selected text.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 36-input-visual-only-page2](../../../design/explorer-review/reference/light/36-input-visual-only-page2.jpg) · [light 36-input-visual-only-page3](../../../design/explorer-review/reference/light/36-input-visual-only-page3.jpg) · [light 36-input-visual-only](../../../design/explorer-review/reference/light/36-input-visual-only.jpg)
