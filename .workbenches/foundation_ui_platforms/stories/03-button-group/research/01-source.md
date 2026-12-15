# Source evidence for Button Group

The Kit checkout uses revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The [coverage finish rule](../../../checks/explorer-coverage/README.md#finish-rule) defines the gallery comparison.

- [Explorer coverage](../../../checks/explorer-coverage/02-settings.md#button)
- [Kit component](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/button/button_group.rs)
- [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L563)
- The Kit component source supplies the behavior reference.

## Behavior evidence

The Kit example lists horizontal and vertical groups. A separate group controls single and multiple selection.

## Registration

The [ButtonStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L76) panel contains the shared ButtonGroup example. ButtonGroup has no dedicated Kit panel.

## Reference images

Shared example in the Button. No dedicated Kit capture exists for this story.
The horizontal and vertical groups appear in the Button panel.

- [Light Kit capture](../../../design/explorer-review/reference/light/10-button.jpg)
- [Light Kit capture continuation 2](../../../design/explorer-review/reference/light/10-button-page2.jpg)
- [Dark Kit capture](../../../design/explorer-review/reference/dark/10-button.jpg)
