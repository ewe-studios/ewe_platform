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
