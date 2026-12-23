# Plan for Toolbar Group gallery example

The owner approves this plan on 15 December 2026.

## Implementation

- Set up the fixture so Bold and Italic are both pressed in Formatting.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that Italic remains pressed in Formatting.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes where supported.
- Verify that Italic remains pressed in Formatting.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).

## Check Toolbar Group in its host

Use the [feature](../features/03-story.md) and [Toolbar source](../research/01-source.md).
The [Kit view](../../../design/explorer-review/reference/light/81-toolbar.jpg) shows the initial groups.
Start with Bold and Italic pressed. Clear Bold and check that only Italic remains pressed.
Start a fresh example with only Bold active. Choose Georgia and activate Underline.
Compare the active treatment of Bold and Underline with idle Italic. Check that Georgia remains selected.
Record both examples in local and signed server modes.
Use Given, When and Then steps. Keep setup, input and measurement in the driver.
