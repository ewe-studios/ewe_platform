# Proposed plan for Toggle Group gallery example

Status: Proposed.

## Implementation

- Set up the fixture so Month is pressed in the Single selection example.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that the period group ends with no selection and the density choice is unchanged.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes where supported.
- Verify that the period group ends with no selection and the density choice is unchanged.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).
