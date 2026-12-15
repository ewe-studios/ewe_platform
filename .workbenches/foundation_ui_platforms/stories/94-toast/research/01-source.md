# Toast source evidence

This example shares `NotificationStory`. Kit has no dedicated `ToastStory` registration. Inspect Keyed in the reference example.
The Foundation outcome concerns the notice key and remaining time. The example provides context for the proposed checks.

## Kit revision

`18cbaf6b64be0cc9d06115526bec6abb172bd21d`

- [crates/story/src/gallery.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L114)
- [crates/story/src/stories/notification_story.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs)
- [crates/base/src/toast.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/toast.rs)
- [crates/component/src/notification.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/notification.rs)

## Explorer evidence

[Example inventory](../../../checks/explorer-coverage/07-dialogs.md#notification) · [Module inventory](../../../checks/explorer-coverage/reference-modules.md)

## Questions and answers (Q&A)

What should the reviewer observe? The notice expires after its remaining time.
What does the image establish? It shows the Notification layout. It cannot establish the action result.

## Approval

This source index makes no claim of owner approval or test success.

## Reference images

Shared example in the Notification. No dedicated Kit capture exists for this story.
The Keyed section appears in both Notification captures. Verify timing and replacement separately.

- [Light Kit capture](../../../design/explorer-review/reference/light/48-notification.jpg)
- [Light Kit capture continuation 2](../../../design/explorer-review/reference/light/48-notification-page2.jpg)

[Story](../STORY.md)
