# Plan for OtpInput · Base behavior

The previous plan records approval on 15 December 2026. This revision awaits review. Product work stays paused. See the [feature](../features/01-base.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that a six-cell code has two groups of three cells.
2. I type 1234.
3. Verify that the code contains 1234 in that order.

Drive the component through a headless test. Use an injected effect recorder for actions that leave the component.

## Verification steps

1. Exercise public keyboard editing across the boundary. Count Change and Complete separately.
2. Normalize full-width digits. Reject a letter, paste and a seventh digit.
3. Verify Backspace removes the last digit. Preserve leading zeros and programmatic defaults.

[Light Kit image](../../../design/explorer-review/reference/light/50-otpinput.jpg)

## Implementation plan

Keep the stored string separate from its visible length. Apply the digit filter only during keyboard input.
Emit Change after an accepted edit. Emit Complete next when the new length equals capacity.
