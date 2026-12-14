# Public desktop control progress

The baseline macOS run rejects the missing public collection, message, and overlay modules.
It also rejects the missing desktop modal focus policy.
The first draft test passes on the existing public Dialog and the corrected CancelButton binding.
The public component library check passes. The final macOS native run passes all 100 tests.
Desktop Language passes 41 checks. Desktop Visual Components passes 29 checks.
Native Integration passes 30 checks. The run has no ignored tests.
The theme regression passes six checks. The wire and vocabulary suite passes 99 checks.

| Control | Behavior in the check |
| --- | --- |
| Alert | Read warning content and invoke its named dismissal. |
| AlertDialog | Reject backdrop dismissal and honor a callback veto. |
| Dialog | Open by name, keep the edited draft and restore the opener through the desktop focus policy. |
| HoverCard | Keep long content available during pointer crossover. |
| Notification | Keep one current notification per event. |
| Popover | Invoke the close action for named supporting content. |
| Progress | Use the same measured value for both presentations. |
| Sheet | Preserve the logical end edge in right-to-left content. |
| Shimmer | Keep the status while reducing motion and reject a duplicate sweep. |
| Skeleton | Replace loading status with content in the same named slot. |
| Spinner | Keep the same loading status across two variants. |
| Tooltip | Remove the hint when its trigger disappears. |
| Attachment | Reject a duplicate retry and keep a removed attachment absent after a late result. |
| Bubble | Expose one named reaction and show its selected state. |
| Clipboard | Send the current draft to an injected writer once. |
| Diff | Skip unchanged lines when visiting changes. |
| EditorDiff | Read the corresponding lines from both revisions. |
| Editor | Keep valid Unicode text after a rejected edit. |
| Message | Route one retry and preserve a separate draft field. |
| MessageScroller | Extend one row and keep the reading key while earlier rows arrive. |
| DataTable | Keep the selected key when rows sort or load. |
| Empty | Reset an empty result through a named action. |
| List | Filter rows without reassigning their keys. |
| Pagination | Disable Next on the last page and keep Previous available. |
| Scrollbar | Bound the logical viewport to the available items. |
| Table | Keep header and cell order. |
| Tree | Keep the child selection when its parent closes. |
| VirtualList | Render a bounded range and restore the selected item after a jump. |

The named cancel frame regression passes on macOS and Linux.
See [the separate cancel check](../desktop-cancel-binding/progress.md).

The tests use the local action path and desktop frames. Native announcements, screen reader actions,
host viewport input, system clipboard access, and Server delivery need independent results.

## Linux acceptance

Dark Tower passes the same 100 headless tests on signed commit
`c7388e9452b40f119a65d883e656fe91cafe4e2e`. No tests are ignored.
The isolated Linux fixture verifies the archive digest and each of its 103 source files.
The overlay includes each changed Rust dependency since the fixture base `3001a995657b`.

The hosted Windows workflow accepts only a package filter. Its desktop phase also runs the existing
window suites, so this headless check has no separate hosted Windows result.

## Additional Forms controls

Mac build rejects the missing portable fields module before implementation.
After that result, the public library adds the six controls below.

| Control | Behavior in the check |
| --- | --- |
| Calendar | Reject invalid leap dates and preserve the selected date after a disabled choice. |
| DatePicker | Require both bounded endpoints and preserve the last committed range after cancellation. |
| TimeField | Wrap a segment, preserve the time across display cycles and reject disabled edits. |
| ColorPicker | Keep the committed color during preview and invalid text entry. |
| OtpInput | Normalize fullwidth digits, complete once, and keep the rendered text masked. |
| Questionnaire | Correct one external error while keeping previous answers. |

## Open desktop gaps

- Scroll input and preserved row offsets need a named desktop viewport connection. [Issue #2356](https://github.com/ewe-studios/ewe_platform/issues/2356)
- Popovers, cards, and hints need placement relative to the named opener. [Issue #2357](https://github.com/ewe-studios/ewe_platform/issues/2357)
- The desktop verification field needs automatic submission after the final valid digit. [Issue #2358](https://github.com/ewe-studios/ewe_platform/issues/2358)
- Native accessibility delivery for live regions has a separate check. [Issue #2354](https://github.com/ewe-studios/ewe_platform/issues/2354)
