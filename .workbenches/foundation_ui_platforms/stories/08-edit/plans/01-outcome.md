# Recover a message

## Evidence and scope

The attachment demo supplies retry and removal actions.
See `crates/story/src/stories/attachment_story.rs` at the [local revision](../../../WORKBENCH.md).
The [feature](../features/01-outcome.md) defines the required result. The example supplies the interaction.

## Visual reference

| Message draft | Alternate state |
| --- | --- |
| Failed → Retry → Attached | Removed → Absent |

## State and actions

Track attachment identity and attempt separately. Ignore late completion after removal. Test draft recovery, undo and accessible navigation between changes.

## Foundation integration

Keep attachment attempts in application state. Route removal through a named action in `foundation_ui_runtime`.
Deliver an old completion after removal. Check the next full view and named update on each host.
Neither output can restore the attachment or erase the draft.

Use the [runtime catalog](../../../runtime-catalog.md) to check local and server delivery.

## Host candidates

| Host | First capability to verify |
| --- | --- |
| Browser | Editable text and file controls |
| Apple mobile | TextEditor and fileImporter |
| Android | BasicTextField and document picker |
| Desktop | Editor and named attachment actions |

## Verification

Write the shared Rust examples before the host drivers. Route each accepted input to the named application action.
Compare visible state, accessible state, focus and action counts after a full view and a named update.
Verify both themes and a language change. Record unavailable native behavior and the effect on the user.
Capture each host before accepting its appearance. Follow the [release conditions](../../../RELEASE.md).

## Independent review check

Deliver completion after removal. Expect one retry action and no success announcement for the removed file.
