# Desktop DatePicker findings

## When does a range change?

[Story 03](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/03-enter/STORY.md) requires a correction to preserve other values.
A draft holds a selection until the user confirms it.
The [Explorer](../../../../backends/foundation_ui/examples/component_explorer/src/panels/forms_samples.rs) keeps one editor for each of the eleven examples.
The preview shares the empty range editor with the detail.
Selecting 29 February changes the draft. Selecting 3 March enables Confirm.
Confirmation changes the result once. A later cancellation keeps the range, single date and prefilled range intact.

## Which dates apply?

The [reference setup](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L52-L148) uses the current date.
Explorer fixes the sample at 8 March 2028 and the starting time at nine in the morning.
This choice makes the [presets](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L174-L195) repeatable.
Last Month subtracts 30 days. Last 90 Days starts on 9 December 2027.
The empty range keeps 2 March unavailable. The previous four-day limit no longer applies because it excludes the presets.

The [date rules](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/calendar.rs#L125-L139) give opposite meanings to interval and range.
The interval permits 8 through 13 March. The range blocks 8 through 15 March.
The custom rule blocks the first five days of a month. The default picker blocks weekends.
The birthday field accepts 1 January 1927 through 31 December 2028.

## Which controls share a result?

The single date and both ranges update one result.
All three time editors update a separate result with seconds.
The [size menu](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L580-L614) starts at Medium.
Explorer uses four buttons to change the size of all openers.

## Inspection limits

The [tests](progress.md#results) count accepted changes. They do not count dispatched messages.
The accessibility checks read button names, roles and selection. They do not verify the disabled flag or spoken announcements.
The size check compares default and plain opener heights. It does not measure every hit target or compare colors and borders.
The birthday check uses typed dates. It does not prove year navigation with a pointer.
The time tests change segments after date confirmation. They do not prove time editing inside the open calendar.
