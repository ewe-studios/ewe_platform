# Skeleton — styled component plan

Product implementation remains paused. This revision awaits review.

[Feature](../features/02-styled-component.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## test plan

Use the [Text layout](../checks/04-acceptance/visuals.md#text) for the loading fixture only.

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The profile is still loading.
3. I inspect the loading profile in the text example. Verify that a round shape precedes a full line and a shorter line.
4. Prepare the second case. The profile has loaded.
5. I inspect the final card. Verify that no loading shape remains beside the profile.

Compare the rendered parts and accessible names in light and dark themes at narrow and wide widths.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## implementation plan

1. Bind the themed parts to the loading state and its replacement content. Keep the action rules in Base.
2. Preserve this rule. A loading shape never receives focus.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit visual references](../research/01-source.md#reference-images)
