# Proposed plan for SpeechButton · Base behavior

This plan describes proposed tests and implementation steps. See the [feature](../features/01-base.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that an available recognizer is idle.
2. I activate the microphone action.
3. Verify that the recognizer receives one start request.

Drive the component through a headless test. Use an injected effect recorder for actions that leave the component.

## Implementation plan

1. Identify the public behavior or example in the linked Kit source.
2. Connect the base behavior to the outcome in the feature.
3. Run the proposed case and record the observed result.
