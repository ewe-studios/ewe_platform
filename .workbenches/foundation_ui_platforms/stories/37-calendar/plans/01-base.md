# Plan for Calendar · Base behavior

The owner approves implementation after the Kit audit. See the [feature](../features/01-base.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that Tuesday 15 December 2026 is selected and Sundays, Wednesdays and Saturdays are disabled.
2. I try to select Saturday 19 December.
3. Verify that Tuesday stays selected and no change is emitted.

Drive the component through a headless test. Use an injected effect recorder for actions that leave the component.

## Implementation plan

1. Supply 16 December 2026 through the host clock. Start each example with an empty selection.
2. Reject Sundays, Wednesdays and Saturdays only in Disabled dates.
3. Count changes after pointer and keyboard input. Expect one for Tuesday and zero for each rejected date.
4. Keep focus movement separate from selection. Check one-day and seven-day steps before Space.

## Acceptance evidence

Use the [gallery cases](../features/03-story.md#scenarios) and [section measurements](../checks/04-acceptance/visuals.md).
Compare [light](../../../design/explorer-review/reference/light/11-calendar.jpg) and [dark](../../../design/explorer-review/reference/dark/11-calendar.jpg).

## Desktop audit for [issue 2781](https://github.com/ewe-studios/ewe_platform/issues/2781)

Use the supplied date to start the month and the year page. Keep the travel preview and Date Picker state separate.
Check December 2026 and the year page from 2016 through 2035. Test February 2028 separately.

![Calendar in the light theme](../../../design/explorer-review/reference/light/11-calendar.jpg)

![Calendar in the dark theme](../../../design/explorer-review/reference/dark/11-calendar.jpg)
