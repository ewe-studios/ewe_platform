# Avatar plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

The owner approves this plan on 15 December 2026. Verification remains separate.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The Avatar panel has a Fallback section. I compare the three fallback examples. Confirm that I see JL, a user symbol and a building symbol.
- B5. Start with this condition. Compare Jason Lee in Image and Fallback. Check his portrait and the initials JL.

## B6 — Compare both groups

Compare the [original Kit image](../features/03-story.md#kit-sections-and-images) with the [group examples](../checks/04-acceptance/gallery.feature).
Use the first three portraits above the first five. Only the lower row has an ellipsis.
Center both rows. Keep the earlier portrait on top at each overlap.
Change each portrait, its order, or one group limit independently. Each wrong observation must fail.
Track the Explorer correction in [issue 2579](https://github.com/ewe-studios/ewe_platform/issues/2579).

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. The fallback depends on the supplied identity.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Run each [named check](../features/03-story.md#named-acceptance-checks). Keep a separate observation and capture for every row.

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
Kit registers `AvatarStory` for this panel. Compare named and unnamed portraits. Test portrait removal in the base example. Compare the simultaneous gallery states separately. Check the user and building symbols.

[Kit visual references](../research/01-source.md#reference-images)

## Gallery verification

Follow the [nine cases](../checks/04-acceptance/gallery.feature) in both modes.
Check the exact copy, section order, image bytes, fallback outlines, overlap order and visible limits.
Select each size and check every diameter. Reject unexpected controls, extra overflow and incorrect menu states.
Use the [section measurements](../checks/04-acceptance/visuals.md) for the remaining capture checks.
Product changes remain on hold.
