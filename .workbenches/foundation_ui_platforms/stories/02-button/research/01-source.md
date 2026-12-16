# Source evidence for Button

The Kit checkout uses revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The [coverage finish rule](../../../checks/explorer-coverage/README.md#finish-rule) defines the gallery comparison.

- [Explorer coverage](../../../checks/explorer-coverage/02-settings.md#button)
- [Kit component](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/button/button.rs)
- [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/button_story.rs#L83)
- [Kit Base module](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/button.rs)

## Behavior evidence

Explorer coverage records one accepted Save and rejects another while Save is busy.
The Kit example uses Press me. Its click handler prints an event. It adds no visible receipt.
The size helper applies to Small Button and both primary Search examples. Only Heart sets a fixed size.
Info takes the final Loading value. The two joined groups omit Loading.
The six icon buttons, Heart and four progress samples have no click handler.

## Registration

The Kit gallery registers [ButtonStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L76) as the dedicated panel.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/10-button.jpg)
- [Light Kit capture continuation 2](../../../design/explorer-review/reference/light/10-button-page2.jpg)
- [Dark Kit capture](../../../design/explorer-review/reference/dark/10-button.jpg)
