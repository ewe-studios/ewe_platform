# Message source evidence

Kit registers `MessageStory` for this component. Inspect all nine sections in the reference example.
The Foundation outcome concerns the message and its attached file. The example provides context for the proposed checks.

## Kit revision

`18cbaf6b64be0cc9d06115526bec6abb172bd21d`

- [crates/story/src/gallery.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L111)
- [crates/story/src/stories/message_story.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_story.rs)
- [crates/component/src/message.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/message.rs)

## Explorer evidence

[Example inventory](../../../checks/explorer-coverage/08-messages.md#message) · [Module inventory](../../../checks/explorer-coverage/reference-modules.md)

## Questions and answers (Q&A)

What should the reviewer observe? Gallery Retry leaves the failed response unchanged. Only the separate base fixture requests a file retry.
What does the image establish? It shows the Message layout. It cannot establish the action result.

## Approval

This source index makes no claim of owner approval or test success.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/45-message.jpg)
- [Light Kit capture continuation 2](../../../design/explorer-review/reference/light/45-message-page2.jpg)
- [Dark Kit capture](../../../design/explorer-review/reference/dark/45-message.jpg)

[Story](../STORY.md)
