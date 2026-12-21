# Attachment source evidence

Kit registers `AttachmentStory` for this component. Inspect Composer in the reference example.
Kit supplies empty remove callbacks. Retry and preview handlers send notifications. The application draft belongs to the separate base checks.

## Kit revision

`18cbaf6b64be0cc9d06115526bec6abb172bd21d`

- [crates/story/src/gallery.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L71)
- [crates/story/src/stories/attachment_story.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/attachment_story.rs)
- [crates/component/src/attachment.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/attachment.rs)

## Explorer evidence

[Example inventory](../../../checks/explorer-coverage/08-messages.md#attachment) · [Module inventory](../../../checks/explorer-coverage/reference-modules.md)

## Questions and answers (Q&A)

What should the reviewer observe? All eight Composer examples stay available. Preview and Open send different messages.
What does the image establish? It shows the Attachment layout. It cannot establish the action result.

## Approval

This source index makes no claim of owner approval or test success.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/05-attachment.jpg)
- [Light Kit capture continuation 2](../../../design/explorer-review/reference/light/05-attachment-page2.jpg)
- [Dark Kit capture](../../../design/explorer-review/reference/dark/05-attachment.jpg)

[Story](../STORY.md)
