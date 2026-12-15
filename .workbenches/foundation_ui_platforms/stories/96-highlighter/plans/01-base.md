# Highlighter — proposed base behavior plan

This proposal needs owner approval before implementation.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. The editor knows the source language.
3. I insert the Rust keyword let. Verify that the keyword range covers the three inserted letters.
4. Prepare the second case. Language support is off after the first copy.
5. I copy the line again. Verify that the source remains identical without language styling.

Read the public state and action count after each step. Use no theme.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Keep the source text and its marked ranges together in the public state transition.
2. Preserve this rule. Styling cannot change the underlying source.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.
