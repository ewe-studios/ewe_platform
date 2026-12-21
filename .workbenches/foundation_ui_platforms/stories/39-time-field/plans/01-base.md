# Plan for TimeField · Base behavior

This revision awaits review. Product changes remain on hold. See the [feature](../features/01-base.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the time is 09:30:00 and seconds has focus.
2. I step up once.
3. Verify that the time becomes 09:30:01.

Drive the component through a headless test. Use an injected effect recorder for actions that leave the component.

## Implementation plan

1. Keep precision, clock cycle, value and active segment separate for each field.
2. Route arrows, digits and period letters through the active segment.
3. Count one change for the seconds step. Reject changes on Disabled.
4. Move focus without emitting a change. Keep hours and minutes intact during seconds edits.
