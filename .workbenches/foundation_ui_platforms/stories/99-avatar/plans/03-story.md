# Avatar plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

The owner approves this plan on 15 December 2026. Verification remains separate.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The Avatar panel has a Fallback section. I compare the three fallback examples. Confirm that I see JL, a user symbol and a building symbol.
- B5. Start with this condition. Compare Jason Lee in Image and Fallback. Check his portrait and the initials JL.

## B6 — Compare both groups

Compare the [original Kit image](../features/03-story.md#kit-sections-and-images) with the [group examples](../features/03-story.md#scenarios).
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

Follow the [gallery examples](../features/03-story.md#scenarios) in both modes.
Check the exact copy, section order, image bytes, fallback outlines, overlap order and visible limits.
Select each size and check every diameter. Reject unexpected controls, extra overflow and incorrect menu states.
Use the [section measurements](../checks/04-acceptance/visuals.md) for the remaining capture checks.

## Desktop status

On 19 December 2026, the owner [resumes implementation](../../../progress.md#start-implementation-on-19-december-2026).
On 20 December, the owner [approves the Kit work](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) after the component audit.
This approval supersedes the earlier Avatar hold.

[Pull request 2756](https://github.com/ewe-studios/ewe_platform/pull/2756) delivers the five desktop examples.
The [desktop comparison](../checks/04-acceptance/desktop/results.md) records 48 matching local and server pairs.
Kit supplies the light reference. The shell, text and shadow differ slightly from Kit.

[Issue 2795](https://github.com/ewe-studios/ewe_platform/issues/2795) tracks the [acceptance test corrections](../../../checks/acceptance-rework/check.md).
Keep that review open for Avatar and the shared [group examples](../../119-avatar-group/features/03-story.md).

## Desktop audit for issue 2755

The approved component review covers the [Avatar feature](../features/03-story.md) and the [group examples](../../119-avatar-group/features/03-story.md).
At the start of the audit, the desktop theme limits the examples to 512 pixels at revision `f1a744278`.
The Kit image shows five wider frames. The first frame starts on row 239.

![Kit Avatar layout at 1141 pixels](../../../design/explorer-review/reference/light/06-avatar.jpg)

1. Check the first loaded view, heading positions and right edge of the Size menu.
2. Measure the 854-pixel frames at a window width of 1141 pixels. Check narrower windows for clipping.
3. Check all four sizes, the initials and both fallback symbols in local and signed server modes.
4. Check both portrait groups. Verify overlap order in both reading directions and the gap before the count.
5. Verify the painted shadows on the custom portraits. Check the fixed shapes after a size change.
6. Run the 40 desktop cases and 11 integration cases. Add checks for uncovered results.
7. Save Mac images beside this story. Compare the light appearance with Kit. Record dark mode separately.
