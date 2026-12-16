# Source evidence for Select

The Kit checkout uses revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The [coverage finish rule](../../../checks/explorer-coverage/README.md#finish-rule) defines the gallery comparison.

- [Explorer coverage](../../../checks/explorer-coverage/02-settings.md#select)
- [Kit component](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/select.rs)
- [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L198)
- [Kit Base module](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/select.rs)

## Behavior evidence

The Search example identifies Programming language and filters the popup. The Search list contains Rust, Go, C++ and JavaScript. Choose Go before testing a change to Rust.

## Registration

The Kit gallery registers [SelectStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L126) as the dedicated panel.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/60-select.jpg)
- [Light Kit capture continuation 2](../../../design/explorer-review/reference/light/60-select-page2.jpg)
