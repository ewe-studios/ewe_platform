# Source evidence for Searchable List

The Kit checkout uses revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The [coverage finish rule](../../../checks/explorer-coverage/README.md#finish-rule) defines the gallery comparison.

- [Explorer coverage](../../../checks/explorer-coverage/02-settings.md#combobox)
- [Kit component](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/searchable_list.rs)
- [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/combobox_story.rs#L121)
- The Kit component source supplies the behavior reference.

## Behavior evidence

The Combobox example uses a shared search delegate. The base test uses a small fixture with Go, Ruby and Rust.

## Registration

The [ComboboxStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L84) panel contains the shared SearchableList example. SearchableList has no dedicated Kit panel.

## Reference images

- [Kit capture, light 18-combobox-page2](../../../design/explorer-review/reference/light/18-combobox-page2.jpg)
- [Kit capture, light 18-combobox](../../../design/explorer-review/reference/light/18-combobox.jpg)
