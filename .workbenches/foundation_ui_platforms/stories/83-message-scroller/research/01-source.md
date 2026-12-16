# MessageScroller source evidence

Kit registers `MessageScrollerStory` for this component. Inspect Streaming responses and Jumping to messages in the reference example.
The Foundation outcome concerns the conversation and its visible row. The example provides context for the proposed checks.

## Kit revision

`18cbaf6b64be0cc9d06115526bec6abb172bd21d`

- [crates/story/src/gallery.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L112)
- [crates/story/src/stories/message_scroller_story.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/message_scroller_story.rs)
- [crates/component/src/message_scroller.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/message_scroller.rs)

## Explorer evidence

[Example inventory](../../../checks/explorer-coverage/08-messages.md#messagescroller) · [Module inventory](../../../checks/explorer-coverage/reference-modules.md)

## Questions and answers (Q&A)

What should the reviewer observe? The view follows the growing response at the end.
What does the image establish? It shows the MessageScroller layout. It cannot establish the action result.

## Approval

This source index makes no claim of owner approval or test success.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/46-messagescroller.jpg)
- [Light Kit capture continuation 2](../../../design/explorer-review/reference/light/46-messagescroller-page2.jpg)

[Story](../STORY.md)

[Seven sections, measured positions and comparison gaps](../checks/04-acceptance/visuals.md)
