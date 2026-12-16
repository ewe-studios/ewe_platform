# HoverCard source evidence

Kit registers `HoverCardStory` for this component. Inspect Long Content and Timing in the reference example.
The Foundation outcome concerns the trigger and its delayed preview. The example provides context for the proposed checks.

## Kit revision

`18cbaf6b64be0cc9d06115526bec6abb172bd21d`

- [crates/story/src/gallery.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L99)
- [crates/story/src/stories/hover_card_story.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs)
- [crates/base/src/hover_card.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/hover_card.rs)
- [crates/component/src/hover_card.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/hover_card.rs)
- [crates/base/examples/showcase/components/hover_card.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/examples/showcase/components/hover_card.rs)

## Explorer evidence

[Example inventory](../../../checks/explorer-coverage/07-dialogs.md#hovercard) · [Module inventory](../../../checks/explorer-coverage/reference-modules.md)

## Questions and answers (Q&A)

What should the reviewer observe? I can read the remaining documentation without moving the parent page.
What does the image establish? It shows the HoverCard layout. It cannot establish the action result.

## Approval

This source index makes no claim of owner approval or test success.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/33-hovercard.jpg)

[Story](../STORY.md)

## Position and appearance

The anchor names the card edge. Kit pairs that edge with the opposite trigger edge.
The styled card adds one spacing unit. The open card clips overflow around its scroll area.

- [Anchor pairs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/popup.rs#L134-L144)
- [Styled offset](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/popover.rs)
- [Section layout](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L395-L445)
