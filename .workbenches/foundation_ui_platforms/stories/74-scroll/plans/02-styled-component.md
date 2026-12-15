# Scroll — Styled component plan

Status: proposed.

## Test plan

1. Set up this case. The content exceeds the viewport height.
2. Scroll to the end of the vertical axis.
3. Verify the result. The final content is visible and stays within the viewport bounds.


## Implementation plan

Render the configured variant. Compare the visible result in light and dark themes.
Record the scenario evidence against [the feature](../features/02-styled-component.md).

- [Reference image 59-scrollbar](../../../design/explorer-review/reference/light/59-scrollbar.jpg)
