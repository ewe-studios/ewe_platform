# Plan for InputGroup · Themed component

This revision awaits owner review. Product work remains paused. See the [feature](../features/02-styled-component.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the read-only address, Copy URL and Select all button share one frame.
2. I move focus from the field to the button.
3. Verify that only the button shows action focus.

Inspect the themed rendering against the source record. Repeat at both review widths in light and dark themes.

## Implementation plan

Measure the first four sections against the light capture. Check icon order and keyboard focus separately.
Use the [section checks](../checks/04-acceptance/visuals.md) and [Kit capture](../../../design/explorer-review/reference/light/37-input-group.jpg).
