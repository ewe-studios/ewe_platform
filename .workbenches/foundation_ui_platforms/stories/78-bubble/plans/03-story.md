# Bubble — gallery acceptance plan

The original approval dates from 15 December 2026. The owner pauses product work during the acceptance review.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. I move focus to the thumbs-up button with Tab.
3. I press Space. Verify that the counts stay at 👍 2 and ✨ 1 without a selection change.
4. Prepare the second case. The reaction starts unselected.
5. I move focus to the reaction without activating it. Verify that the selection and count stay unchanged.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Comparison order

Use the [full scenarios](../checks/04-acceptance/gallery.feature) for each step.
Compare the [first image](../../../design/explorer-review/reference/light/09-bubble.jpg) with Variants, Alignment, Reactions and Group.
Compare the [second image](../../../design/explorer-review/reference/light/09-bubble-page2.jpg) with the six remaining sections.

1. Read each heading, description and message in order. Check treatment, alignment, spacing and attachment edges.
2. Verify both counts after focus, keyboard activation and pointer activation.
3. Inspect the guide destination. Confirm that Open report leaves the page unchanged.
4. Expand and collapse the review. Check all sentences and the paired chevrons.
5. Hover over each indicator. Open the failure details. Check dismissal by Escape and outside click separately.
6. Check the file tile, wrapping and success treatment.

## implementation plan

1. Compose the Bubble example with named targets. Use the same actions on each supported host.
2. Preserve this rule. The application supplies the reaction count.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit visual references](../research/01-source.md#reference-images)
