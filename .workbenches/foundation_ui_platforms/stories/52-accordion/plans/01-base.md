# Accordion — Base plan

The owner approves this revised plan and the Kit reference on 20 December 2026. Implement Accordion first.

## Test plan

1. Start with accessibility and account open. Open content. Only content and account remain open.
2. Enable Multiple. Open animation, then close it. Check that content and account stay open.
3. Try Disabled item and both globally disabled groups. Compare all seven expansion states before and after.
4. Exercise Enter, Space and Tab. Check focus after skipping Disabled item.

## Implementation plan

[Issue 2727](https://github.com/ewe-studios/ewe_platform/issues/2727) tracks the difference between the previous sample and the Kit gallery.

1. Keep separate expansion state for Default and Custom style. Start with accessibility and account open.
2. Route each named header action to its own group. Apply Multiple and Disabled to both groups.
3. Keep Disabled item unavailable. Preserve open answers when the user enables Disabled.
4. Verify focus, Enter, Space and Tab with the same actions in both delivery modes.

## Visual target

![Kit Accordion with Default and Custom style](../../../design/explorer-review/reference/light/02-accordion.jpg)

Use the [Kit source and images](../research/01-source.md#reference-images) for the initial state.
Use the [gallery scenarios](../features/03-story.md#scenarios) for changes after an action.
