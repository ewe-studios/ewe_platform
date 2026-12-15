# Highlighter — proposed gallery acceptance plan

This proposal needs owner approval before implementation.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. I edited a Rust keyword in the editor.
3. I copy the edited line. Verify that the marked range follows the edit and the copy matches the updated line.
4. Prepare the second case. Language support is off after the first copy.
5. I copy the line again. Verify that the source remains identical without language styling.

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Compose the Highlighter example with named targets. Use the same actions on each supported host.
2. Preserve this rule. Styling cannot change the underlying source.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[light 28-editor](../../../design/explorer-review/reference/light/28-editor.jpg)
