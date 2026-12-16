# Marker plan — Styled component

[Story](../STORY.md) · [Feature](../features/02-styled-component.md) · [Source index](../research/01-source.md)

The owner approves this plan on 15 December 2026. Verification remains separate.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B3. Start with this condition. Both notices appear in Variants. I compare Earlier messages and Unread messages. Confirm that a separator marks the first and a border marks the second.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Read the base result and apply theme values. Keep the accessible content synchronized with the visible result.
3. Enforce this rule. The variant determines the frame around the text.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The themed component owns visible layout and color. The base behavior owns the result.
Use `backends/foundation_ui/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Compare visible content, geometry and accessible names at both widths.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
Compare light and dark themes with the same content.

[Kit visual references](../research/01-source.md#reference-images)

[Section measurements and limits](../checks/04-acceptance/visuals.md) · [Light Kit image](../../../design/explorer-review/reference/light/44-marker.jpg)

Product work remains paused. The earlier approval does not cover these corrections.

Check the two equal lines beside Earlier messages. Reject a box around Unread messages.
Compare trailing Today with the centered Today in Separator. Only the trailing example omits the second line.
