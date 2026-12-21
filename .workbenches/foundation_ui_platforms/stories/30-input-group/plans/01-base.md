# Plan for InputGroup · Base behavior

This revision awaits owner review. Product work remains paused. See the [feature](../features/01-base.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the address field contains https://gpui-kit.com.
2. I invoke Select all.
3. Verify that the selection covers https://gpui-kit.com.

Drive the component through a headless test. Use an injected effect recorder for actions that leave the component.

## Implementation plan

Verify selection by copying the full address. Reject typing over it. Keep disabled actions silent.
Use the [section checks](../checks/04-acceptance/visuals.md) and [Kit capture](../../../design/explorer-review/reference/light/37-input-group.jpg).
