# Plan for Switch gallery example

The earlier plan records approval on 15 December 2026. This revision awaits review. Product work remains paused.

## Implementation

- Set up the fixture so Airplane mode is disabled and on.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Expose the result for inspection so the check can confirm that Airplane mode stays on and emits no change.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in local and in-process server modes.
- Verify that Airplane mode stays on and emits no change.
- Record the input path and observed result. Keep the result pending until the check runs.

- Run the [sixteen cases](../checks/04-acceptance/gallery.feature) from fresh fixtures.
- Compare exactly nine switches against the [section measurements](../checks/04-acceptance/visuals.md).
- Check the four size choices. Change Destructive first and preserve all nine values.
- Check label activation, Space, focus, rejected input and the number of accepted changes.
- Record the differences for each theme. Keep product changes on hold.

## Reference

Use the [source evidence](../research/01-source.md).
