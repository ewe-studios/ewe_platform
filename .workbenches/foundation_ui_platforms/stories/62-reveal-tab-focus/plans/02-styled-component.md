# RevealTabFocus — Styled component plan

The original plan records approval on 15 December 2026. The revision awaits review. Product work remains paused.

Compare the [initial geometry](../checks/04-acceptance/visuals.md). Check the fixed inner height and the narrower inner inputs.
Scroll Field 8 above the inner clip while Field 9 keeps focus. Check the entire row after Shift+Tab.
Record the missing dark reference separately.

## Test plan

1. Set up this case. Field 9 has focus inside the inner scroll area.
2. Press Shift+Tab to reach a clipped Field 8.
3. Verify the result. Field 8 appears with focus inside both scroll areas.

## Implementation plan

Render the configured variant. Compare the visible result in light and dark themes.
Record the scenario evidence against [the feature](../features/02-styled-component.md).

- [Kit visual references](../research/01-source.md#reference-images)
