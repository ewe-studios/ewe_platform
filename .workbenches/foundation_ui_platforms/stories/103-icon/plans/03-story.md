# Icon plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

The previous plan records approval on 15 December 2026. This comparison update leaves product implementation on hold.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The gallery shows the inline search example. I inspect Search and Searching. Confirm that Search shows a magnifying glass and Searching shows a rotating open circle.
- B5. Start with this condition. The Icon panel is open. I inspect Custom Size. Confirm that I see 10 centered inside a small outlined square.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. The busy example remains distinct from the available command.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Run each [named check](../features/03-story.md#named-acceptance-checks). Keep a separate observation and capture for every row.

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
Kit registers `IconStory` for this panel. Activate Search and read “Search selected from the button.” Compare the copied symbol, button and custom size examples.

[Kit visual references](../research/01-source.md#reference-images)

## Gallery comparison

Use the [light image](../../../design/explorer-review/reference/light/34-icon.jpg) and [measured layout](../checks/04-acceptance/visuals.md).
Run [all examples](../checks/04-acceptance/gallery.feature) through the [desktop checks](../checks/04-acceptance/check.md).
Check the initial state, button selection, menu selection by pointer and Enter, and dismissal after a button selection.
Try Searching, each heart and 10 separately. Reject any changed report from those controls.
Check both arrow copies, all seven symbols, the two corner symbols and the three heart colors.
Record each missing observation from the visual checklist. Keep product work on hold.
