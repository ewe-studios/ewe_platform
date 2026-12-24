# Plan for Native Menu behavior

The [owner decision](../../../progress.md#kit-review-and-desktop-implementation-on-20-december-2026) covers this audited component.
Review the [host behavior](03-story.md#deliver-the-host-menu) and [Kit presentation](../../../design/explorer-review/reference/light/47-nativemenu.jpg).
Verify simulated requests separately from the live system menu.

## Implementation

- Set up the fixture so a supported host receives a menu with one enabled item.
- Use the public control interface to perform the action in the [scenario](../features/01-base.md).
- Expose the result for inspection so the check can confirm that the application receives the matching item action once.

## Test

- Check the disabled command and Escape with an empty action log.
- Select Search (SVG bytes) and verify one Search action. Keep the label separate from its value.
- Start with a fresh fixture and confirm the starting state.
- Observe the control through its public behavior contract without a renderer.
- Verify that the application receives the matching item action once.
- Record the input path and observed result. Keep the result pending until the check runs.

## Reference

Use the [source evidence](../research/01-source.md).
