# WindowBorder — Story plan

The owner approves this plan on 15 December 2026.

## Test plan

1. Set up this case. The desktop host uses a window border with an untiled left edge.
2. Tile the left edge.
3. Verify the result. The tiled edge loses its outer inset.
4. Set up the second case. A supported desktop window has a free right edge.
5. Drag the right edge to the right.
6. Verify the result. Width increases and height stays fixed.
7. Check only the edges the platform exposes to the application.

## Implementation plan

Open the example by its name. Use its visible controls and record each result.
Record the scenario evidence against [the feature](../features/03-story.md).
