# Input test migration

The [Input story](../../stories/28-input/STORY.md) and the
[Component Explorer plan](../../plans/component-explorer.md) identify the checks for this split.

| Check | Test | Observation |
| --- | --- | --- |
| Decimal rules | [Input unit tests](../../../../backends/foundation_ui/tests/units/input/mod.rs) | Five display cases preserve signs, grouping, and precision. Five invalid drafts return no display value. |
| Pattern rules | [Input unit tests](../../../../backends/foundation_ui/tests/units/input/mod.rs) | Four display cases preserve partial code groups. Four invalid drafts return no display value. |
| Rendered format | [Explorer Input integration tests](../../../../backends/foundation_ui/examples/component_explorer/tests/integration/panels/input.rs) | Render the amount field with three fractional digits and recover that exact format from its classes. |

All 18 formatter cases match the original inputs and expected results. Each case has one owner.
The submit and mobile focus checks in the same Explorer module retain their original assertions.

## Verification

Run these commands on the arm64 Mac with the configured Cargo cache and worktree target.

```sh
cargo test --locked -p foundation_ui --test units
cargo test --locked -p component_explorer --test integration panels::input::
```

The unit target passed both tests. The Explorer filter passed all three tests.
A source comparison confirmed all moved cases and both retained tests.
The Rust format check and the Git whitespace check passed.

## Controlled failures

The Rust compiler linked temporary test copies to the same libraries that Cargo built.
The unmodified roundtrip check passed in isolation.
Each changed expectation failed at its assertion.

| Changed expectation | Observed value |
| --- | --- |
| Decimal display `-2345.00` | `-2,345.00` |
| Partial code display `xyz1b2` | `xyz-1b2` |
| Recovered format with two fractional digits | Decimal format with three fractional digits |

The temporary copies and their binaries were removed.
