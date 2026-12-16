# Plan for Editor · Base behavior

The previous plan records approval on 15 December 2026. This revision awaits review. See the [feature](../features/01-base.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the latest edit changed print() to print(x).
2. I undo the edit.
3. Compare the complete document with print().

Drive the component through a headless test. Use an injected effect recorder for actions that leave the component.

## Implementation plan

1. Identify the public behavior or example in the linked Kit source.
2. Connect the base behavior to the outcome in the feature.
3. Run the case and record the observed result.
