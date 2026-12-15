# Proposed Root plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

This proposal awaits owner approval. It records no test result.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The first window has an open dialog. I change language with a dialog open in one of two windows. Confirm that the dialog remains in its original window.
- B5. Start with this condition. The dialog remains open after the language change. I dismiss that dialog. Confirm that its trigger receives focus in the same window.

## Implementation after approval

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. Dismissal restores focus in the originating window.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for the proposed changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
The window check uses `DialogStory` as its example. Kit has no separate Root registration. Use the dialog as a focus example across two windows. Use Tab and reverse Tab inside a dialog. Check both windows before and after dismissal.

Dialog context only. Verify focus separately. [1320x1000-dark Dialog](../../../design/explorer-review/foundation/1320x1000-dark/components/Dialog.png) · [640x760-light Dialog](../../../design/explorer-review/reference-followup/640x760-light/components/Dialog.png)
