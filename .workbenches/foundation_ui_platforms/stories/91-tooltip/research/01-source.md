# Tooltip source evidence

Kit registers `TooltipStory` for this component. Inspect all nine groups in the [visual review](../checks/04-acceptance/visuals.md).
The Foundation outcome concerns the trigger and its pending hint. The example provides context for the proposed checks.

## Kit revision

`18cbaf6b64be0cc9d06115526bec6abb172bd21d`

- [crates/story/src/gallery.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L149)
- [crates/story/src/stories/tooltip_story.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tooltip_story.rs)
- [crates/base/src/tooltip.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/tooltip.rs)
- [crates/component/src/tooltip.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/tooltip.rs)
- [crates/base/examples/showcase/components/tooltip.rs](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/examples/showcase/components/tooltip.rs)

## Explorer evidence

[Example inventory](../../../checks/explorer-coverage/07-dialogs.md#tooltip) · [Module inventory](../../../checks/explorer-coverage/reference-modules.md)

## Questions and answers (Q&A)

What should the reviewer observe? The tip disappears and the next control can receive focus.
What does the image establish? It shows the Tooltip layout. It cannot establish the action result.

## Approval

This source index makes no claim of owner approval or test success.

## Reference images

The light capture ends at the top of the Removed trigger frame. It shows no open hint.

- [Light Kit capture](../../../design/explorer-review/reference/light/82-tooltip.jpg)

[Story](../STORY.md)
