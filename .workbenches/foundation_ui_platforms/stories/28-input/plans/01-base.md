# Plan for Input · Base behavior

This revision awaits owner review. Product implementation stays paused. See the [feature](../features/01-base.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the phone field is empty.
2. I enter 4155550198.
3. Verify that the raw value is 4155550198.

Drive the component through a headless test. Use an injected effect recorder for actions that leave the component.

## Implementation plan

1. Use the [24 cases](../checks/04-acceptance/gallery.feature) and [visual criteria](../checks/04-acceptance/visuals.md).
2. Keep raw digits separate. Reject punctuation in the suffix field. Preserve adjacent text during token deletion.
3. Check each outcome in Local and signed Server modes. Record failures separately from visual observations.
