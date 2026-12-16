# Notification gallery review

[Acceptance scenarios](gallery.feature) · [Story](../../STORY.md) · [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs)

Compare the full page with each Kit image. Scroll to the remaining examples before you finish.

- [View 1](../../../../design/explorer-review/reference/light/48-notification.jpg)
- [View 2](../../../../design/explorer-review/reference/light/48-notification-page2.jpg)

## Review both modes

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
