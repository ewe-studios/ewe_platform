# Sidebar — Styled component plan

The original plan records approval on 15 December 2026. These revisions remain proposed. Product work stays paused.

## Test plan

1. Set up this case. The open sidebar is on the right in Icon mode.
2. Collapse it.
3. Verify the result. The collapsed icon rail appears on the right.

Measure 220 pixels expanded and 48 collapsed in Icon mode. Offcanvas releases all width. Fixed hides the toggle.
Compare the [Kit light image](../../../design/explorer-review/reference/light/66-sidebar.jpg) with the [section checks](../checks/04-acceptance/visuals.md).
Run the [examples](../checks/04-acceptance/gallery.feature) locally and through the in-process server.

## Implementation plan

Render the configured variant. Compare the visible result in light and dark themes.
Record the scenario evidence against [the feature](../features/02-styled-component.md).

- [Kit visual references](../research/01-source.md#reference-images)
