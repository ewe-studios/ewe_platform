# Plan for Editor · Base behavior

The owner requests implementation and validation on 19 December 2026. See the [feature](../features/01-base.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the latest edit changed print() to print(x).
2. I undo the edit.
3. Compare the complete document with print().

Drive the component through a headless test. Use an injected effect recorder for actions that leave the component.

## Implementation plan

1. Identify the public behavior or example in the linked Kit source.
2. Connect the base behavior to the outcome in the feature.
3. Run the case and record the observed result.

## Verify the running Explorer

![Kit example](../../../design/explorer-review/reference/light/28-editor.jpg)

Edit 72 to 84. Change the font size. Undo the edit and keep the selected size.
Compare the named controls and source text in Local and signed Server modes.
Check the visible layout against the Kit image. Record any difference in [issue 2574](https://github.com/ewe-studios/ewe_platform/issues/2574).
