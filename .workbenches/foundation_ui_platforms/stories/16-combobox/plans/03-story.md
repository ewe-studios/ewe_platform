# Plan for Combobox gallery example

The owner approves this plan on 15 December 2026.

## Implementation

- Set up the fixture so the sample permits at most two frameworks and already shows two chips.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that two chips remain selected.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes where supported.
- Verify that two chips remain selected.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).
