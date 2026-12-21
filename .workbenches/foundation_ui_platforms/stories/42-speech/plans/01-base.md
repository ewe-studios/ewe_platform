# Plan for Speech · Base behavior

The previous plan records approval on 15 December 2026. This revision awaits review. Product work stays paused. See the [feature](../features/01-base.md) and [source record](../research/01-source.md).

## Test plan

Reject late results after cancellation. Separate an empty final result from a nonempty result. Preserve the draft on failure.

1. Set up the example so that the draft contains Plan and the recognizer emits a partial result.
2. I cancel recognition.
3. Verify that the draft still contains Plan.

Drive the component through a headless test. Use an injected effect recorder for actions that leave the component.

## Implementation plan

1. Identify the public behavior or example in the linked Kit source.
2. Connect the base behavior to the outcome in the feature.
3. Run the case and record the observed result.
