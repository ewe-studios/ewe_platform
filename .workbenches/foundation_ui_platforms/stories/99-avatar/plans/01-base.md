# Avatar plan — Base

[Story](../STORY.md) · [Feature](../features/01-base.md) · [Source index](../research/01-source.md)

The owner approves this plan on 15 December 2026. Verification remains separate.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B1. Start with this condition. Jason Lee has a portrait and initials. I request his identity. Confirm that the portrait takes priority.
- B2. Start with this condition. Jason Lee has a named portrait. I remove his portrait. Confirm that the initials JL replace the missing portrait.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Keep the input rules independent of the theme. Expose the observed result through the public component contract.
3. Enforce this rule. An available portrait takes priority over initials.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The headless behavior owns the result without drawing it. The caller owns the source values.
Use `backends/foundation_ui/src/` for these changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Compare the returned values and the original input after each action.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
Observe the result without a window or theme.

[Source index](../research/01-source.md)

## Preview checks

Compare the original portrait bytes before removal and after restoration. Verify JL after removal and after a failed load.
Check the source separately in each state. Keep the unnamed portrait and initials example unchanged.
Use the [detail reference](../checks/04-acceptance/visuals.md#image) only for the loaded image.
