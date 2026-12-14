# Desktop collection input

The first macOS simulated run reproduces three failures.
The first corrected run passes vertical drag, tree keyboard input, and table selection and sort.
The wide viewport first fails because its padded row takes the viewport width.
The horizontal correction moves the wide row on one axis and leaves fitting content fixed.

The final macOS simulated run passes all five input tests with zero ignored.
The six existing collection checks also pass.
Table loading keeps the active sort and selected key while it rejects a repeated key.

Physical input and live assistive technology remain separate checks.
Programmatic scrollbar positioning still uses the discrete model.
The current Tree selection action addresses visible entries.

## Check the remaining catalog inputs

The macOS simulated desktop passes six checks with zero ignored.
DataTable sends one load request after wheel input reaches the loaded end. Selection stays with its row key.
List Go To reveals the requested row inside the measured viewport.
Shift-F10 opens Tree file commands. Rename receives the selected file key.
The 50-page result shows ten numbered controls. The disabled example keeps page four and sends no action.
The Status header covers two columns. Its cells keep their header descriptions across plain and bordered styles.
VirtualList returns from Top to selected row 50 and then selects row 51.

See [issue #2380](https://github.com/ewe-studios/ewe_platform/issues/2380).

[Check steps](check.md) · [Findings](learnings.md) · [Issue #2373](https://github.com/ewe-studios/ewe_platform/issues/2373)

## Scrollbar placement

The first macOS test moved the wide row to −320 pixels. Changing sides then reset its position to zero.
macOS and Dark Tower Linux each pass all six collection input tests. Zero tests are ignored.
The test moves the bars from bottom right to top left. It keeps the same row order and horizontal offset.
It then drags each moved bar and checks that it controls only its own axis.

See [issue #2391](https://github.com/ewe-studios/ewe_platform/issues/2391).
