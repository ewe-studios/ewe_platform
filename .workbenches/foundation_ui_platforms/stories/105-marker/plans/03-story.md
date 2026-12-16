# Marker plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

The owner approves this plan on 15 December 2026. Verification remains separate.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The Alignment section contains a delivery failure. I inspect the failed delivery notice. Confirm that Retry appears beside the failure text.
- B5. Start with this condition. The Alignment section is open. I inspect Delivered. Confirm that the status sits at the trailing edge.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. The caller supplies the adjacent action.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Run each [named check](../features/03-story.md#named-acceptance-checks). Keep a separate observation and capture for every row.

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
Kit registers `MarkerStory` for this panel. Compare the spinner with the moving text highlight. Check the information symbol, centered notice, Retry and Open draft.

[Kit visual references](../research/01-source.md#reference-images)

[Section measurements and limits](../checks/04-acceptance/visuals.md) · [Light Kit image](../../../design/explorer-review/reference/light/44-marker.jpg)

Product work remains paused. The earlier approval does not cover these corrections.

Run all 13 [gallery cases](../checks/04-acceptance/gallery.feature) in both modes.
Compare ten sections and 34 rows. Keep Retry with the failed send only.
The Status failure has no action. Neither button has a Kit callback.
The loading examples appear together. Exclude Project files, Start loading and reset controls from detail.
