# Plan for ColorPicker · Base behavior

The previous plan records approval on 15 December 2026. This revision keeps product work on hold. See the [feature](../features/01-base.md) and [source record](../research/01-source.md).

## Test plan

1. Start two independent pickers at #6366F1 and one without a value.
2. Preview red-500 in the accent. Check the draft and confirm zero changes after pointer exit and Escape.
3. Select red-500. Count one accent change to #EF4444 and check both neighbors.
4. Commit #FF0000 to the blank picker. Reject #GG0000 without replacing red.

## Implementation plan

1. Keep the committed value separate from the preview, active tab and open state.
2. Parse hexadecimal edits before updating the preview. Commit valid submissions on Enter.
3. Record change events at the public boundary. Check counts separately from visible results.

[Kit image](../../../design/explorer-review/reference/light/17-colorpicker.jpg) · [Section measurements](../checks/04-acceptance/visuals.md)
