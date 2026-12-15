# Toast — proposed base behavior plan

This proposal needs owner approval before implementation.

[Feature](../features/01-base.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Proposed test plan

1. Write all acceptance scenarios first. Give each case separate data.
2. Prepare the first case. A temporary notice has a key and an expiry delay.
3. I send the same key again. Verify that one notice remains for that key.
4. Prepare the second case. I pause a notice before it expires.
5. The expiry time passes while the stack stays paused. Verify that the notice does not disappear.

Read the public state and action count after each step. Use no theme.
Use a fixture to own the host driver and reset each case. Keep host operations outside the scenario.

## Proposed implementation plan

1. Keep the notice key and remaining time together in the public state transition.
2. Preserve this rule. Paused time never consumes the remaining delay.
3. Run the acceptance cases again. Add unit tests for every covered branch.
4. Test the boundaries between layers where applicable.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.
