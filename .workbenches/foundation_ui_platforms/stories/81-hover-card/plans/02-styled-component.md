# HoverCard — styled component plan

The earlier plan records approval on 15 December 2026. These corrections await review. Product work stays paused.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

Measure the 450 pixel default content and 320 pixel profile row. Check the portrait and three profile lines.
Check the documentation viewport at 440 by 180 pixels. Check each anchor with room on both sides.
[Kit light capture](../../../design/explorer-review/reference/light/33-hovercard.jpg) · [Measurements](../checks/04-acceptance/visuals.md) · [Cases](../checks/04-acceptance/gallery.feature)


1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The long documentation card is open.
3. I scroll the long card to its final line. Verify that the last line is visible and the page keeps its position.
4. Prepare the second case. The card is scrolled to its last line.
5. I dismiss the card. Verify that the parent page retains its original scroll position.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Bind the themed parts to the trigger and its delayed preview. Keep the action rules in Base.
2. Preserve this rule. The card owns its own scroll position.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit visual references](../research/01-source.md#reference-images)
