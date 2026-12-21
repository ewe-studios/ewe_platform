# Plan for Textarea · Themed component

This revision awaits owner approval. Product work stays on hold. See the [feature](../features/02-styled-component.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that a narrow textarea holds a long sentence.
2. I open the field with wrapping enabled.
3. Verify that the sentence continues on the next display line and its value stays intact.

Inspect the themed rendering against the source record. Use the two light captures at their original width.

## Proposed work

1. Compare fixed heights, row limits and clipping with the [measured fields](../checks/04-acceptance/visuals.md).
2. Check the spelling underline, prompts, attachment actions and token icons.
3. Compare disabled actions with editable actions. Check their effects on the draft and status.
