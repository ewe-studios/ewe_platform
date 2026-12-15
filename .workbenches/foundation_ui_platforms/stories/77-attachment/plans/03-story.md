# Attachment — proposed gallery acceptance plan

This proposal needs owner approval before implementation.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. Photo.png is retrying in Composer after a network error.
3. I remove it before completion. Verify that the file leaves the draft and the text stays editable.
4. Prepare the second case. I remove the file during retry.
5. The removed file reports success late. Verify that the file stays absent and no success announcement occurs.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Compose the Attachment example with named targets. Use the same actions on each supported host.
2. Preserve this rule. A late result cannot restore a removed file.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[dark 05-attachment](../../../design/explorer-review/reference/dark/05-attachment.jpg) · [light 05-attachment-page2](../../../design/explorer-review/reference/light/05-attachment-page2.jpg) · [light 05-attachment](../../../design/explorer-review/reference/light/05-attachment.jpg)
