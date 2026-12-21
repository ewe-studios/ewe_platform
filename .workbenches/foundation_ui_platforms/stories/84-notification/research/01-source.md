# Notification source evidence

Kit registers `NotificationStory` for this component. Inspect Keyed and Title and description in the reference example.
The Foundation outcome concerns the task key and its active notice. The example provides context for the proposed checks.

## Kit revision

`18cbaf6b64be0cc9d06115526bec6abb172bd21d`

- [crates/story/src/gallery.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L114)
- [crates/story/src/stories/notification_story.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/notification_story.rs)
- [crates/component/src/notification.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/notification.rs)

## Explorer evidence

[Example inventory](../../../checks/explorer-coverage/07-dialogs.md#notification) · [Module inventory](../../../checks/explorer-coverage/reference-modules.md)

## Questions and answers (Q&A)

What should the reviewer observe? Two notices appear with separate task labels.
What does the image establish? It shows the Notification layout. It cannot establish the action result.

## Approval

This source index makes no claim of owner approval or test success.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/48-notification.jpg)
- [Light Kit capture continuation 2](../../../design/explorer-review/reference/light/48-notification-page2.jpg)

[Story](../STORY.md)

## Source checks for the gallery

[StorySection and toolbar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L392-L578) define centered wrapping groups and joined toolbar buttons.
[Toast ordering](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/toast.rs#L146-L199) keeps the newest active entries and replaces a repeated key.
[Card rendering](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/notification.rs#L405-L509) dismisses on a body action. Close stops propagation.
The story removes only ManualOpenNotification. System only bypasses the application stack.
See the [measured sections](../checks/04-acceptance/visuals.md).
