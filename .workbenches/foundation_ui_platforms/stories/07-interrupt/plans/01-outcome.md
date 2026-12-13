# Dismiss a dialog

## Evidence and scope

The dialog demo includes a text field before the dialog and separate footer actions.
See `crates/story/src/stories/dialog_story.rs` at the [local revision](../../../WORKBENCH.md).
The [feature](../features/01-outcome.md) defines the required result. The example supplies the interaction.

## Visual reference

| Open dialog | Alternate state |
| --- | --- |
| Draft → Dialog → Draft | Running → Cancelled |

## State and actions

Track the opener by name. Isolate modal focus and restore it after dismissal. Distinguish cancellation, success and failure. Check announcement priority.

## Foundation integration

Use the shared cancellation action in `foundation_ui_runtime`. Keep browser focus handling and native dismissal callbacks in their adapters.
Dismiss once during an announcement. Check one cancellation, the unchanged draft and focus on the named opener.

Use the [runtime catalog](../../../runtime-catalog.md) to check local and server delivery.

## Host candidates

| Host | First capability to verify |
| --- | --- |
| Browser | Modal dialog and live region |
| Apple mobile | Sheet or confirmationDialog |
| Android | AlertDialog |
| Desktop | Window overlay with focus restoration |

## Verification

Write the shared Rust examples before the host drivers. Route each accepted input to the named application action.
Compare visible state, accessible state, focus and action counts after a full view and a named update.
Verify both themes and a language change. Record unavailable native behavior and the effect on the user.
Capture each host before accepting its appearance. Follow the [release conditions](../../../RELEASE.md).

## Independent review check

Keep focus inside the dialog until keyboard or assistive dismissal. Repeat the cancellation report and verify a single announcement.
