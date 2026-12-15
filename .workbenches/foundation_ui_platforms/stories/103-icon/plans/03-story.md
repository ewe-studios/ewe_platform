# Proposed Icon plan — Story

[Story](../STORY.md) · [Feature](../features/03-story.md) · [Source index](../research/01-source.md)

This proposal awaits owner approval. It records no test result.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B4. Start with this condition. The gallery shows the inline search example. I inspect Search and Searching. Confirm that I can distinguish the action from its busy state.
- B5. Start with this condition. The Icon panel is open. I open Custom Size. Confirm that I can read the size label 10.

## Implementation after approval

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Use the component in the Explorer example. Give each action a named target. Keep demonstration data outside production state.
3. Enforce this rule. The busy example remains distinct from the available command.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The gallery owns the example data and navigation. The component supplies the visible result.
Use `backends/foundation_ui/examples/component_explorer/src/` for the proposed changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Run each [named check](../features/03-story.md#named-acceptance-checks). Keep a separate observation and capture for every row.

Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
Kit registers `IconStory` for this panel. Activate Search and read “Search selected from the button.” Compare the copied symbol, button and custom size examples.

[1320x1000-light Icon](../../../design/explorer-review/foundation/1320x1000-light/components/Icon.png) · [640x760-light Icon](../../../design/explorer-review/foundation/640x760-light/components/Icon.png)
