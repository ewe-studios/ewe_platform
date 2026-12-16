# ThemeColors plan — Base

[Story](../STORY.md) · [Feature](../features/01-base.md) · [Source index](../research/01-source.md)

The previous plan records approval on 15 December 2026. These revisions await review. Product work stays paused.

## Acceptance tests first

Use an independent fixture for each scenario in `tests/acceptance/`.
The scenario calls named steps. A driver supplies the input and returns the observation.

- B1. Start with this condition. The window uses a light theme. I select a different dark theme for preview. Confirm that the preview names the dark theme.
- B2. Start with this condition. A dark preview is open in a light window. I leave the preview unapplied. Confirm that the active theme remains light.

## Kit comparison

Keep the active theme independent of the preview. Confirming another preview clears the value filter and keeps Search.
Filter by rounded eight-bit red, green, blue and alpha channels before text search.
This comparison includes inherited matches even when Inherited Colors is clear.
Otherwise hide inherited entries unless requested. Drop empty categories.
Trim Search and ignore case. Match category or entry substrings, or a hexadecimal prefix with one optional leading hash.
Display lowercase channel bytes by truncation. Include alpha only below full opacity.

## Implementation

1. Write the acceptance cases and confirm that each detects an incorrect result.
2. Keep the input rules independent of the theme. Expose the observed result through the public component contract.
3. Enforce this rule. Only an explicit application changes the active theme.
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
