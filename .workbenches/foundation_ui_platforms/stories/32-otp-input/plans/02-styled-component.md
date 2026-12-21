# Plan for OtpInput · Themed component

The previous plan records approval on 15 December 2026. This revision awaits review. Product work stays paused. See the [feature](../features/02-styled-component.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the first three cells of a grouped code are full.
2. I enter one more digit.
3. Verify that the first cell after the gap fills and focus advances to the next cell.

Inspect the themed rendering against the source record. Repeat at both review widths in light and dark themes.

## Verification steps

1. Compare every row with the [section anchors](../checks/04-acceptance/visuals.md).
2. Check the fourth mask and fifth focus ring after typing 1234 in Default.
3. Reveal all rows. Compare Medium and Large with the fixed custom row.

[Light Kit image](../../../design/explorer-review/reference/light/50-otpinput.jpg)

## Implementation plan

Split the visible positions into equal groups for these examples. Center a digit or Asterisk inside each populated cell.
Use the next empty position for focus. Clamp it to the last position when full.
Apply disabled styling without an active ring.
