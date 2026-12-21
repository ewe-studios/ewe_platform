# StatusBar — Styled component plan

The previous plan records approval on 15 December 2026. These revisions await review. Product work remains paused.

## Test plan

1. Set up this case. Editor has a branch at the start and encoding at the end.
2. Render the status bar.
3. Verify the result. The main branch and UTF-8 appear in their assigned regions.

## Implementation plan

Render the configured variant. Compare the visible result in light and dark themes.
Record the scenario evidence against [the feature](../features/02-styled-component.md).

- [Kit visual references](../research/01-source.md#reference-images)

## Additional checks

1. Match each [frame and strip](../checks/04-acceptance/visuals.md) at the light capture size.
2. Check icon colors, both separators and the partial progress ring.
3. Check the two pinned groups and the free space between them.
4. Record dark theme results separately. Kit supplies only the light image.
