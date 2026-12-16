# Shimmer — styled component plan

The earlier plan records approval on 15 December 2026. These revisions await review. Product implementation stays paused.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

Check each [section layout](../checks/04-acceptance/visuals.md). Measure the 24 rem wrapping region at wide and narrow widths.
Compare the line breaks before and after reduced motion. Check that only the processing title moves in Attachment.

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The animated label wraps across two lines.
3. I enable reduced motion on a wrapping label. Verify that the highlight stops and the text keeps its line breaks.
4. Prepare the second case. The label spans two lines.
5. I disable animation. Verify that the text does not collapse onto a single line.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Bind the themed parts to the label and its replay count. Keep the action rules in Base.
2. Preserve this rule. Animation never replaces the label text.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit visual references](../research/01-source.md#reference-images)
