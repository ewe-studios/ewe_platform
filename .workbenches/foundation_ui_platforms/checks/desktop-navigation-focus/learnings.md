# Desktop workspace navigation findings

## Keep focus when a named view changes

Capture the focused control before the old frame changes.
When a disclosure closes, find its opener in the new frame.
An Accordion trigger stays focused when it expands. Tab then reaches its enabled content.

Keep the selected tab and keyboard focus separate.
Save the last focused child by workspace name and tab key while the workspace stays mounted.

## Preserve route semantics and text selection

The right-to-left Breadcrumb already reverses its measured order and divider.
A route still needs the Link role when the host presents it as an interactive control.

Use the desktop text layout to convert pointer coordinates to character boundaries.
Keep selection in the named text run while the document scrolls.
Give the Welcome document a bounded viewport so that long content can move.
