# Plan for Native Menu gallery example

The previous plan records approval on 15 December 2026. This revision awaits review. Product work stays paused.

## Implementation

- Set up the fixture so the Native Menu panel is open on a supported host.
- Use the public control interface to perform the action in the [scenario](../features/03-story.md).
- Start Word Wrap checked. Read its current value each time Builder API or Dropdown opens.
- Keep the Edit definition separate. Send ordinary actions to the focused story without adding a report.

## Test

- Start with a fresh fixture and confirm the starting state.
- Exercise the example in Local and signed Server modes where supported.
- Run all [gallery scenarios](../checks/04-acceptance/gallery.feature) in both modes.
- Compare the [Kit light capture](../../../design/explorer-review/reference/light/47-nativemenu.jpg) with the [measurements](../checks/04-acceptance/visuals.md).
- Check that Github requests https://github.com once and Disabled item has no effect.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).
