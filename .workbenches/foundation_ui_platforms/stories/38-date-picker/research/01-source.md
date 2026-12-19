# DatePicker source

The Kit registers [DatePickerStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L87) for DatePicker.

The base reference defines behavior before the themed component presents it.

- [Explorer coverage](../../../checks/explorer-coverage/03-forms.md#datepicker)
- [Base reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/date_picker.rs)
- [Themed reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/time/date_picker.rs)
- [Example source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs)

The links use Kit revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`. Coverage records contain the current verification status.

## Reference images

These Kit captures show the panel layout and visible states.

- [Light Kit capture](../../../design/explorer-review/reference/light/21-datepicker.jpg)
- [Light Kit capture continuation 2](../../../design/explorer-review/reference/light/21-datepicker-page2.jpg)

## Source details

The [calendar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/calendar.rs#L290-L295) excludes the upper year.
The [picker](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/time/date_picker.rs#L404-L430) keeps time editing open after a new date.
The [input sizes](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/sizing.rs) determine the height at each toolbar setting.

The [Kit calendar](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/calendar.rs#L259-L269) emits a selection when both endpoints are valid.
The [picker](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/time/date_picker.rs#L404-L430) accepts that range and closes.
The [Foundation confirmation example](../checks/04-acceptance/confirmation.feature) uses the separate application workflow from the locked story features.
