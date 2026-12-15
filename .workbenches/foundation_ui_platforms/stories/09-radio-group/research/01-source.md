# Source evidence for Radio Group

The Kit checkout uses revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The [coverage finish rule](../../../checks/explorer-coverage/README.md#finish-rule) defines the gallery comparison.

- [Explorer coverage](../../../checks/explorer-coverage/02-settings.md#radio)
- [Kit component](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/radio.rs)
- [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/radio_story.rs#L73)
- [Kit Base module](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/radio_group.rs)

## Behavior evidence

The Kit example stores separate delivery and billing selections.

## Registration

The [RadioStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L121) panel contains the shared RadioGroup example. RadioGroup has no dedicated Kit panel.

## Reference images

Shared example in the Radio. No dedicated Kit capture exists for this story.
The Radio panel shows grouped choices, including Billing cycle.

- [Light Kit capture](../../../design/explorer-review/reference/light/55-radio.jpg)
