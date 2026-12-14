# Change a setting

## Evidence and scope

The switch demo binds a product update preference to a click handler.
See `crates/story/src/stories/switch_story.rs` at the [local revision](../../../WORKBENCH.md).
The [feature](../features/01-outcome.md) defines the required result. The example supplies the interaction.

## Visual reference

| Product updates | Alternate state |
| --- | --- |
| Off → On | Locked → Locked |

## State and actions

Use a named Boolean value and a disabled flag. Commit one accepted change. Reject duplicate activation and restore focus after menu dismissal.

## Foundation integration

Keep the [original switch fixture](../../../../../backends/foundation_ui_native/tests/acceptance/choose/mod.rs) as a baseline for the native frame contract.
Run the scenario from the [Component Explorer settings cases](../../../../../backends/foundation_ui/examples/component_explorer/README.md#open-a-settings-case).
Map the switch through `foundation_ui_wire`. Bind its named action once in `foundation_ui_runtime`.
Compare the browser input with each native control. Verify one accepted change and zero changes when locked.

Use the [runtime catalog](../../../runtime-catalog.md) to check local and server delivery.

## Host candidates

| Host | First capability to verify |
| --- | --- |
| Browser | Checkbox with switch semantics |
| Apple mobile | SwiftUI Toggle |
| Android | Compose Switch |
| Desktop | Focusable switch with checked state |

## Verification

Write the shared Rust examples before the host drivers. Route each accepted input to the named application action.
Compare visible state, accessible state, focus and action counts after a full view and a named update.
Verify both themes and a language change. Record unavailable native behavior and the effect on the user.
Capture each host before accepting its appearance. Follow the [release conditions](../../../RELEASE.md).

## Independent review check

Check one named action for keyboard or assistive activation. Expect zero actions from the locked switch.
