# Proposed SankeyChart plan — Base

[Story](../STORY.md) · [Feature](../features/01-base.md) · [Source index](../research/01-source.md)

This proposal awaits owner approval. It records no test result.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B1. Start with this condition. Revenue sends 60 to costs and 40 to profit. I trace the profit branch. Confirm that the branch carries 40 from revenue to profit.
- B2. Start with this condition. The branches carry 60 to costs and 40 to profit. I inspect the costs branch. Confirm that its amount stays 60 and excludes profit.

## Implementation after approval

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Keep the input rules independent of the theme. Expose the observed result through the public component contract.
3. Enforce this rule. Every flow connects a specific source and destination.
4. Run the acceptance cases again. Cover the underlying decisions in `tests/units/`.
5. Check interactions across module boundaries in `tests/integration/` where applicable.

The headless behavior owns the result without drawing it. The caller owns the source values.
Use `backends/foundation_ui/src/` for the proposed changes.
Keep fixtures in `tests/infra/fixtures/` under the corresponding package.

## Verification and evidence

Compare the returned values and the original input after each action.
Record input, observed result and comparison for each case. Report any mismatch with the case number.
Observe the result without a window or theme.

[Source index](../research/01-source.md)
