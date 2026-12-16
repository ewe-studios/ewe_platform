# ColorPicker source

The Kit registers [ColorPickerStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L83) for ColorPicker.

The base reference defines behavior before the themed component presents it.

- [Explorer coverage](../../../checks/explorer-coverage/03-forms.md#colorpicker)
- [Base reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/color_picker.rs)
- [Themed reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/color_picker.rs)
- [Example source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/color_picker_story.rs)

The links use Kit revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`. Coverage records contain the current verification status.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/17-colorpicker.jpg)

## Source details

- [Theme defaults for text and corner radii](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/mod.rs#L805-L813)
- [Accent row and clipped sample](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/color_picker_story.rs#L95-L134)

- [Section and toolbar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L391-L611)
- [Control sizes](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/sizing.rs#L281-L320)
- [Field caret](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/select.rs#L43-L68)
- [Palette values](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-colors.json)
- [Theme colors](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/theme/default-theme.json)

The trigger reads the committed value. Hover entry writes the popup preview.
Leaving a square does not call `clear_preview`. Closing changes the open state.
Check the committed display after Escape. Do not infer a reset of the hidden draft.
The blank picker needs a preview before the hexadecimal input appears.
