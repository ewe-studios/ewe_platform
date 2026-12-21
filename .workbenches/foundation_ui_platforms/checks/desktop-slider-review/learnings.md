# Desktop Slider findings

The [reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/slider_story.rs) defines eight groups.
The playback track doubles its value every quarter of its width.
The output track places zero decibels at four fifths of its width.
The four color controls increase from bottom to top.
The previous desktop adapter reads horizontal input only. [Issue 2485](https://github.com/ewe-studios/ewe_platform/issues/2485) tracks that limitation.

The desktop frame accepts unsigned integer values. Volume therefore stores an offset from minus 255.
Playback uses hundredths of a multiple. The output position uses one thousand equal steps.
This last mapping approximates continuous movement. The readout shows one decimal place.
The public Slider carries formatted text for assistive output. Its numeric value still uses the integer track units.
The lower and upper price endpoints share one RangeSlider. Each endpoint has a separate name.
The price display reads both values after each accepted action.
The copy command receives the current hexadecimal value. The application rejects any stale value.
