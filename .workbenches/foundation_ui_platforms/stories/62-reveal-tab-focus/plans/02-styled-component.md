# RevealTabFocus — Styled component plan

The owner approves this plan on 15 December 2026.

## Test plan

1. Set up this case. Field 9 has focus inside the inner scroll area.
2. Press Shift+Tab to reach a clipped Field 8.
3. Verify the result. Field 8 appears with focus inside both scroll areas.

## Implementation plan

Render the configured variant. Compare the visible result in light and dark themes.
Record the scenario evidence against [the feature](../features/02-styled-component.md).

- [Kit visual references](../research/01-source.md#reference-images)
