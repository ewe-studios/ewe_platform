# RevealTabFocus — Story plan

Status: proposed.

## Test plan

1. Set up this case. Field 10 has focus inside Nested scroll areas.
2. Press Shift+Tab.
3. Verify the result. Field 9 receives focus and appears in the inner viewport.
4. Set up the second case. Field 10 has focus and Field 11 is below the outer viewport.
5. Press Tab.
6. Verify the result. Focus reaches Field 11 and the outer viewport exposes it.
7. Check that scrolling to reveal a field preserves its value.

## Implementation plan

Open the example by its name. Use its visible controls and record each result.
Record the scenario evidence against [the feature](../features/03-story.md).

- [Reference image 58-reveal-tab-focus](../../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg)
