# RevealTabFocus — Styled component plan

Status: proposed.

## Test plan

1. Set up this case. Field 9 has focus inside the inner scroll area.
2. Press Shift+Tab to reach a clipped Field 8.
3. Verify the result. Field 8 appears with focus inside both scroll areas.


## Implementation plan

Render the configured variant. Compare the visible result in light and dark themes.
Record the scenario evidence against [the feature](../features/02-styled-component.md).

- [Reference image 58-reveal-tab-focus](../../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg)
