# Shell plan — Base

[Story](../STORY.md) · [Feature](../features/01-base.md) · [Source index](../research/01-source.md)

The earlier plan records approval on 15 December 2026. This revision awaits review. Product work stays paused.

Check tick zero and the first update for all ten symbols. Test feed replacement, shared watches and independent pauses.
[Gallery cases](../checks/04-acceptance/gallery.feature) · [Kit images and measurements](../checks/04-acceptance/visuals.md)

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B1. Start with this condition. The desktop market board uses a live feed. I select the faster quote feed. Confirm that one feed becomes active.
- B2. Start with this condition. The faster feed is active. I select that feed again. Confirm that the board count stays unchanged.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Keep the input rules independent of the theme. Expose the observed result through the public component contract.
3. Enforce this rule. A feed choice replaces the previous choice.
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
