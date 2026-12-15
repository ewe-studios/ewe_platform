# Alert — proposed gallery acceptance plan

This proposal needs owner approval before implementation.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The reporting and desktop update banners appear together.
3. I close the read-only reporting banner. Verify that the reporting banner disappears and the desktop update notice remains.
4. Prepare the second case. The banner has already closed.
5. I try to close the absent banner again. Verify that the close count stays at one.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Compose the Alert example with named targets. Use the same actions on each supported host.
2. Preserve this rule. Each close action affects only its own banner.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[dark 03-alert](../../../design/explorer-review/reference/dark/03-alert.jpg) · [light 03-alert-page2](../../../design/explorer-review/reference/light/03-alert-page2.jpg) · [light 03-alert](../../../design/explorer-review/reference/light/03-alert.jpg)
