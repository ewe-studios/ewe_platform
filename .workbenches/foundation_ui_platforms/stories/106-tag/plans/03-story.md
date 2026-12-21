# Tag plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

The owner approves this revision on 20 December 2026 for pull request 2673.
Implement the gallery examples in Local and signed Server modes.
Keep the existing checks. Compare the rendered examples with the following Kit captures.

- [Light Kit capture](../../../design/explorer-review/reference/light/76-tag.jpg)

Run all seven [gallery cases](../features/03-story.md#scenarios) in both modes. Measure all 44 tags at each size.
Check the equal Small and XSmall dimensions and the restored Medium layout.

[Tag measurements and visual checks](../checks/04-acceptance/visuals.md)

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The shared size is Medium. I change the shared size from Medium to Large. Confirm that the labels grow across all five groups.
- B5. Start with this condition. The Tag panel is open. I compare Rounded and Square. Confirm that the square tags have no rounded corners.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. The shared size reaches every tag group.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Run each [named check](../features/03-story.md#named-acceptance-checks). Keep a separate observation and capture for every row.

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
Kit registers `TagStory` for this panel. Count 44 tags across Default, Outline, Rounded, Square and Colors. Check that the color list excludes Gray.

[Kit visual references](../research/01-source.md#reference-images)
