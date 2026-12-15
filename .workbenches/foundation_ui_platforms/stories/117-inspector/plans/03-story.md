# Proposed Inspector plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

This proposal awaits owner approval. It records no test result.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The desktop inspector is open. I switch selection between two named elements. Confirm that the inspector shows the second element and its style.
- B5. Start with this condition. The second element is selected. I submit an invalid edit. Confirm that the diagnostic appears without changing either element.

## Implementation after approval

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Open the desktop inspector over two named Explorer controls. Apply valid changes only to the selection.
3. Enforce this rule. Selection determines which style the inspector displays.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The desktop window supplies the named elements. The inspector owns the selection and edit diagnostics.
Use `backends/foundation_ui/examples/component_explorer/src/` for the proposed changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Repeat in Local and signed Server modes on supported hosts. Compare the selected element with the inspector entry.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
Inspector is a desktop window tool. It has no separate Kit gallery registration. Use the desktop inspector on two named controls. Compare a valid edit with an invalid edit on the second control.

Gallery context only. No inspector capture is available. [design gallery-desktop](../../../design/gallery/gallery-desktop.png)
