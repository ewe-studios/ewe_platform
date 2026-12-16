# Welcome plan — Base

[Story](../STORY.md) · [Feature](../features/01-base.md) · [Source index](../research/01-source.md)

The owner approves this plan on 15 December 2026. Verification remains separate.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B1. Start with this condition. The introduction is open. I open Introduction again. Confirm that one introduction stays open.
- B2. Start with this condition. One Introduction panel is already open. I return to the same panel. Confirm that no duplicate page appears.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Keep the input rules independent of the theme. Expose the observed result through the public component contract.
3. Enforce this rule. One introduction serves repeated requests.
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

## Revision for review

The earlier approval applies to the previous plan. Product changes remain paused.
Request Introduction twice. Return from the gallery. Count one document and reject a second copy of the opening sentence.
Use the [original Kit captures and section measurements](../checks/04-acceptance/visuals.md).
Follow the [gallery cases](../checks/04-acceptance/gallery.feature) and record failures separately for each delivery mode.
