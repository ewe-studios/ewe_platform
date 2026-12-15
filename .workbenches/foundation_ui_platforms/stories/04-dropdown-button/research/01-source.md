# Source evidence for Dropdown Button

The Kit checkout uses revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The [coverage finish rule](../../../checks/explorer-coverage/README.md#finish-rule) defines the gallery comparison.

- [Explorer coverage](../../../checks/explorer-coverage/02-settings.md#dropdownbutton)
- [Kit component](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/button/dropdown_button.rs)
- [Kit example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dropdown_button_story.rs#L77)
- The Kit component source supplies the behavior reference.

## Behavior evidence

The Export button records the primary action. The arrow offers CSV export and PDF download.

## Registration

The Kit gallery registers [DropdownButtonStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L92) as the dedicated panel.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/26-dropdownbutton.jpg)
