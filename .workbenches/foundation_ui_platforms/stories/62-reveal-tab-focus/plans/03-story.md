# RevealTabFocus — Story plan

The original plan records approval on 15 December 2026. The revision awaits review. Product work remains paused.

Run all [gallery scenarios](../checks/04-acceptance/gallery.feature) in both delivery modes.
Compare [the Kit image and measured anchors](../checks/04-acceptance/visuals.md). Reject extra controls and a flat list.
Type Draft in Field 10. Return through Field 4 and verify that only Field 10 changes.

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

- [Kit visual references](../research/01-source.md#reference-images)
