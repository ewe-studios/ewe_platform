# Notification — proposed gallery acceptance plan

This proposal needs owner approval before implementation.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. A Notification and B Notification each appear once in Keyed.
3. I choose A Notification again. Verify that two notices appear with separate task labels.
4. Prepare the second case. A task has announced cancellation.
5. The same cancellation arrives again. Verify that the task produces only one cancellation announcement.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Compose the Notification example with named targets. Use the same actions on each supported host.
2. Preserve this rule. Each task key identifies at most one visible notice.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 48-notification-page2](../../../design/explorer-review/reference/light/48-notification-page2.jpg) · [light 48-notification](../../../design/explorer-review/reference/light/48-notification.jpg)
