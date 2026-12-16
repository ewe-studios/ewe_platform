# Plan for LiveRegion · Base behavior

The owner approves this plan on 15 December 2026. See the [feature](../features/01-base.md) and [source record](../research/01-source.md).

## Test plan

1. Set up the example so that the status changes from empty to Saved 1 time.
2. I render Saved 1 time again.
3. Verify that the announcement queue contains one update.

Drive the component through a headless test. Use an injected effect recorder for actions that leave the component.

## Implementation plan

1. Keep the same region identity while the text changes.
2. Check empty, first, repeated and changed messages with the public update operation.
3. Check speech separately with the [reader procedure](../checks/04-acceptance/check.md).
