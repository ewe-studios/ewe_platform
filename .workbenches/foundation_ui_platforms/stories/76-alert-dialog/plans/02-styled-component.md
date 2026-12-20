# AlertDialog — styled component plan

The owner approves the component review and implementation sequence on 20 December 2026. See the [gallery plan](03-story.md).

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The discard confirmation is open.
3. I inspect the Discard Draft footer. Verify that Discard uses the danger style and Cancel has an outline.
4. Prepare the second case. The confirmation has no title.
5. I open Continue without Title. Verify that the body remains readable without an empty heading.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Bind the themed parts to the pending decision and its allowed actions. Keep the action rules in Base.
2. Preserve this rule. A blocked choice never commits the destructive action.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit visual references](../research/01-source.md#reference-images)

## Reference comparison

[Section measurements and open states](../checks/04-acceptance/visuals.md) · [Local Kit image](../../../design/explorer-review/reference/light/04-alertdialog.jpg)

Check the red information symbol beside Delete File and the centered warning triangle above the permission title.
Compare the equal account and update columns, stacked permission actions and single full-width Sign in.
