# Collapsible — Story plan

Status: proposed.

## Test plan

1. Set up this case. The Settings example shows Notification settings.
2. Expand Notification settings.
3. Verify the result. Its options become visible below the trigger.
4. Set up the second case. The Nested example has a closed parent and child.
5. Open the parent without activating the child.
6. Verify the result. The child row appears with its own details still hidden.
7. Closing the group hides its options and preserves their values.

## Implementation plan

Open the example by its name. Use its visible controls and record each result.
Record the scenario evidence against [the feature](../features/03-story.md).

- [Reference image 16-collapsible](../../../design/explorer-review/reference/light/16-collapsible.jpg)
