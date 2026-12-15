# Proposed AvatarGroup plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

This proposal awaits owner approval. It records no test result.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The Avatar panel shows two groups. I compare the six and eleven portrait groups. Confirm that the first shows three portraits and the second shows five with an ellipsis.
- B5. Start with this condition. The indicator is enabled and the group is full. I inspect a group exactly at its limit. Confirm that no overflow symbol appears.

## Implementation after approval

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. An ellipsis requires both overflow and an enabled indicator.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for the proposed changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
This example shares `AvatarStory`. Kit has no separate AvatarGroup registration. The Base showcase also uses initials and a count. Compare the default limit of three with five of eleven. Distinguish the initials example with +3 from the portrait ellipsis.

[1320x1000-light Avatar](../../../design/explorer-review/foundation/1320x1000-light/components/Avatar.png) · [640x760-light Avatar](../../../design/explorer-review/foundation/640x760-light/components/Avatar.png)
