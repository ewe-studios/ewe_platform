# Plan for Clipboard · Base behavior

The original plan records approval on 15 December 2026. The revised plan awaits review. Product work stays paused. See the [feature](../features/01-base.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the current field value changes from first to second.
2. I activate copy.
3. Verify that the clipboard receives second once.

Drive the component through a headless test. Use an injected effect recorder for actions that leave the component.

## Implementation plan

1. Identify the public behavior or example in the linked Kit source.
2. Connect the base behavior to the outcome in the feature.
3. Run the case and record the observed result.

## Effect checks

Count writes and callbacks for each provider. Advance simulated time by 1999 milliseconds, then one more millisecond.
Reject a second write before expiry. Keep the other provider available.
Compare empty, padded and edited values from the [examples](../checks/04-acceptance/gallery.feature) without trimming.
