# Plan for Label · Base behavior

The original plan records approval on 15 December 2026. The revised plan awaits review. See the [feature](../features/01-base.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the label contains AAA中文BB.
2. I search for 中文.
3. Verify that the result spans exactly the two matching characters.

Drive the component through a headless test. Use an injected effect recorder for actions that leave the component.

## Implementation plan

1. Identify the public behavior or example in the linked Kit source.
2. Connect the base behavior to the outcome in the feature.
3. Run the case and record the observed result.

Check 中文 at bytes 3..9, system at 7..13 and Design at 0..6. Exclude the end offset.
Reject interior prefix matches and empty matches. Preserve the source during masking.
