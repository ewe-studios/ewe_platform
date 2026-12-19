# Notification gallery review

[Acceptance scenarios](../../features/03-story.md#scenarios) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/48-notification.jpg)
- [View 2](../../../../design/explorer-review/reference/light/48-notification-page2.jpg)

## Review both modes


**Pending local test mapping.** The paths and case names below refer to the local worktree. This documentation update excludes the revised tests.

Use the [visual measurements](visuals.md) and desktop scenarios (`backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/notification/spec.rs`).
Start each case with a fresh gallery. Confirm TopRight and 10. Record the host, mode, control, result and differences.
Read notification text before automatic dismissal. Verify one checked item per menu and every placement.
At a limit of one, repeat A after B. Only A remains visible. Restore two and check both.
Open Click vs Close. Expect “on_click vs on_close” and “Click the body to fire on_click; click the X to close. Watch the console.”
Read the console for body and close counts. Retry dismisses without adding a result label.
Show in Manual close reads “You can close this notification by clicking the Close button.”
Wait past the ordinary timeout. Dismiss All twice. Keep the unrelated Lifecycle notice.
On macOS use a bundled application with permission. On Windows configure application identity.
Verify both system messages in the notification center. Activate each and verify application focus and one click event.
Verify the custom link target. Record blocked host observations separately. Never count missing system evidence as a pass.

### Host observations

Follow the [stack and color procedure](visuals.md#manual-card-and-stack-measurements) for both delivery modes.
Use the light theme for the sampled button fills. Record the display scale and window size.
Start a fresh run for each callback check. Clear the console before the action.
Click the Lifecycle body. Expect one on_click event followed by one on_close event.
Reopen Lifecycle. Hover the upper trailing corner. Click Close. Expect one on_close event and zero on_click events.
Choose Show Notification using the keyboard. Check that focus stays on the trigger.
Keep the pointer outside the stack. After six seconds the ordinary notice disappears. Manual and Lifecycle notices remain.
Open Custom content. Inspect the destination of Click here. Expect https://github.com/longbridge/gpui-kit exactly.

### Map the former “Read the four headings” case

Use a fresh stack for each row. Choose the button under Title and description once.
Keep the pointer outside the stack. Compare the exact supporting text in [each example](../../features/03-story.md#scenarios).
The proposed desktop cases check the icon, title and detail in both modes.
Time the entry, active period and exit separately on the host. Record the first settled frame and final empty stack.

| Written example | Icon | Title | Desktop case |
| --- | --- | --- | --- |
| Choose Info in Title and description | Info | All changes saved | `titled_info` |
| Choose Success in Title and description | CircleCheck | Payment received | `titled_success` |
| Choose Warning in Title and description | TriangleAlert | Connection unstable | `titled_warning` |
| Choose Error in Title and description | CircleX | Request failed | `titled_error` |

“Show B Notification” retains `keep_both_keys`. “Expand both keyed notices” covers its hover result on the host.
“Choose Dismiss All” and “Repeat Dismiss All” map to the first and second checks in `dismiss_all_only_removes_manual`.
All other gallery examples retain their earlier names.
