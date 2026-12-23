# RadarChart plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

The owner approves this plan on 15 December 2026. Verification remains separate.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The profile cards use two products. I open Alpha vs Beta. Confirm that two filled profiles share the labeled spokes.
- B5. Start with this condition. The radar group is open. I open Beta Profile. Confirm that the outline has no visible interior fill.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. The profile style distinguishes comparisons from an outline.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
This example shares `ChartStory`. Kit has no separate RadarChart registration. Compare Product Score, Alpha vs Beta, Review Grades and Beta Profile. Check the dots on Review Grades.

[Kit visual references](../research/01-source.md#reference-images)

### Follow each product marker

The owner approves this correction for all four profiles in [the radar example](../features/03-story.md#follow-a-product-between-spokes).
Use the [original radar drawing](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/chart/radar_chart.rs#L630-L689).
Follow the [shared point plan](../../102-chart/plans/03-story.md#verify-point-highlights-across-the-gallery-2897).

1. Select a spoke halfway between the center and its label.
2. Check one temporary marker per product at the score. Keep the fixed Review Grades dots.
3. Move from Performance to Reliability. Check both paths before the markers reach the new scores.
4. Move outside the plot. Check the shrinking rings and the final plot without temporary markers.
5. Repeat with reduced motion. Verify that the final frame appears immediately.
