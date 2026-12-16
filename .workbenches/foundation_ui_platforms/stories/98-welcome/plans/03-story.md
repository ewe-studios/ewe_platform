# Welcome plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

The owner approves this plan on 15 December 2026. Verification remains separate.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The gallery lists Introduction. I open Introduction. Confirm that the panel title reads Introduction.
- B5. Start with this condition. The introduction extends beyond the visible area. I scroll down the introduction. Confirm that I can select a new passage without opening another panel.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. The Welcome route opens Introduction directly.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Run each [named check](../features/03-story.md#named-acceptance-checks). Keep a separate observation and capture for every row.

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
Kit registers `WelcomeStory` for this panel. Check the scrollable project introduction without a zoom button. Select text near the end.

[Kit visual references](../research/01-source.md#reference-images)

## Revision for review

The earlier approval applies to the previous plan. Product changes remain paused.
Check all 12 cases in Local and signed Server modes. Enter the Welcome route once. Reject a second open step, reset and zoom.
Use the [original Kit captures and section measurements](../checks/04-acceptance/visuals.md).
Follow the [gallery cases](../checks/04-acceptance/gallery.feature) and record failures separately for each delivery mode.
