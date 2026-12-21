# Accordion — Story plan

The owner approves this revised plan and the Kit reference on 20 December 2026. Implement Accordion first.

## Test plan

1. Open Accordion from Components in each delivery mode.
2. Run the [27 scenarios and four size examples](../features/03-story.md#scenarios) with fresh fixtures.
3. Compare every visible answer and expansion state. Check the unavailable actions and independent settings.
4. Compare the [light Kit image](../../../design/explorer-review/reference/light/02-accordion.jpg) with the [visual checklist](../checks/04-acceptance/visuals.md).

## Implementation plan

[Issue 2727](https://github.com/ewe-studios/ewe_platform/issues/2727) tracks the difference between the previous sample and the Kit gallery.

1. Replace the old three-row sample in `src/panels/navigation_samples.rs`. Keep the public Accordion entry.
2. Place Size and Options above Default. Show all four questions and three Custom style settings in Kit order.
3. Replace checks for the old sample with the [case mapping](../checks/04-acceptance/check.md#case-mapping).
4. Verify 31 gallery examples through 36 checks per mode. Run both local and server delivery.
5. Compare initial and changed states in the same theme. Save the actual captures separately from the Kit original.
6. Report missing platform checks under the [release conditions](../../../RELEASE.md). Keep incomplete results open.

## Visual target

![Kit Accordion with Default and Custom style](../../../design/explorer-review/reference/light/02-accordion.jpg)

Use the [Kit source and images](../research/01-source.md#reference-images) for the initial state.
Use the [gallery scenarios](../features/03-story.md#scenarios) for changes after an action.
