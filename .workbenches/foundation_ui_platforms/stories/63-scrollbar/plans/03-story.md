# Scrollbar — Story plan

The owner approves this plan on 15 December 2026.

## Test plan

1. Set up this case. The Wide data set overflows horizontally and vertically.
2. Select TopLeft from Placement while BottomRight is active.
3. Verify the result. The vertical track moves left and the horizontal track moves to the top.
4. Set up the second case. The Wide data set has a nonzero horizontal offset.
5. Drag the vertical thumb.
6. Verify the result. The vertical movement leaves the horizontal offset at its new position.
7. Switch to Short and check that any fitting axis has no draggable thumb.

## Implementation plan

Open the example by its name. Use its visible controls and record each result.
Record the scenario evidence against [the feature](../features/03-story.md).

- [Kit visual references](../research/01-source.md#reference-images)
