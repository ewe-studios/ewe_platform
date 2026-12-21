# Plan for Rating behavior

The earlier plan records approval on 15 December 2026. Product work stays paused pending review of these revisions.

## Implementation

- Set up the fixture so an editable five-star rating is at two.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that the rating changes to four.

## Test

- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that the rating changes to four.
- From five, select one and expect zero. Repeat from five with two and expect one.
- Reject any change from disabled input.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).
