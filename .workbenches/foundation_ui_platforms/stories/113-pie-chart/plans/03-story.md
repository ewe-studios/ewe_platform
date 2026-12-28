# PieChart plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

The owner approves this plan on 15 December 2026. Verification remains separate.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The pie examples are available. I compare Traffic Sources and Browser Share. Confirm that the first uses a disk and the second uses a ring.
- B5. Start with this condition. The pie group is open. I open Revenue by Region in the pie group. Confirm that each labeled slice identifies its region.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. Each pie card retains its category labels or legend.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
This example shares `ChartStory`. Kit has no separate PieChart registration. Compare Traffic Sources, Browser Share, Plan Mix and Revenue by Region. Check the gaps between the Plan Mix slices.

[Kit visual references](../research/01-source.md#reference-images)

### Animate sector selection

The owner approves the [sector examples](../features/03-story.md#move-between-sectors) on 21 December 2026.
Compare the [original sector behavior](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/chart/pie_chart.rs#L525-L568).

1. Use the original spring with a 180-millisecond response for selection and release.
2. Keep the center hole and each gap inactive. Preserve the original tooltip text.
3. Check the radius and opacity during movement, after a direction change and after exit.
4. Check all four cards in both desktop modes. Keep Replay separate from pointer motion.
5. Repeat with reduced motion. Check the final state immediately.
