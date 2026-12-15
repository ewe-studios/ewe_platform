# Plan for SpeechWaveform · Base behavior

The owner approves this plan on 15 December 2026. See the [feature](../features/01-base.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that a capture delivers silence and then nonzero samples.
2. I read the resulting levels.
3. Verify that the second level is higher than the first.

Drive the component through a headless test. Use an injected effect recorder for actions that leave the component.

## Implementation plan

1. Identify the public behavior or example in the linked Kit source.
2. Connect the base behavior to the outcome in the feature.
3. Run the case and record the observed result.
