# DatePicker · Gallery story

## Context

The Kit registers [DatePickerStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L87) for DatePicker. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: DatePicker Gallery story

  Rule: The user can confirm a corrected range

    Scenario: Confirm a corrected range
      Given the Empty range draft runs from 29 February to 3 March 2028
      When I activate Confirm
      Then the picker closes and the field displays both dates
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Confirm a corrected range | The picker closes and the field displays both dates. |

## Scope

Own the example setup and observation needed to confirm a corrected range. The base and themed features own reusable behavior.

## Laws

L1. The field shows the accepted endpoints after confirmation.

## Invariants

I1. An incomplete draft preserves the accepted range.

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Default.** Open. Compare the initial date and clear control with the reference. [date_picker_story.rs:197](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L197-L214)
  - [x] Yesterday, Last Week and Last Month select 7 March, 1 March and 7 February 2028. Clear restores the prompt.
  - [x] Saturday and Sunday reject focus and clicks. Friday accepts a click.
  - [ ] Check the initial Medium state and the 280-pixel width. [date_picker_story.rs:204](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L204)
- **Date and time.** Open. Check the position and appearance of all three time fields. [date_picker_story.rs:217](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L217-L248)
  - [x] Advance one minute. The shared result includes seconds.
  - [x] With seconds starts at nine in the morning after date selection. Advance one second and clear the field. [date_picker_story.rs:233](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L233)
  - [x] Advance the 12-hour clock through noon. Clear it without changing the minute example. [date_picker_story.rs:240](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L240)
  - [ ] Compare all three fields at each toolbar setting. Check time input with the calendar open. [date_picker_story.rs:226](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L226)
- **Disabled dates.** Open. Check the inactive appearance and accessible disabled flag on all three controls. [date_picker_story.rs:251](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L251-L270) · [date_picker_story.rs:258](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L258)
  - [x] The interval rejects 7 and 14 March and accepts 13 March.
  - [x] The excluded range rejects 8 and 15 March and accepts 16 March.
  - [x] The custom rule rejects 1 and 5 March and accepts 6 March.
  - [x] Each blocked day keeps its unselected state. The accepted change count stays unchanged.
  - [ ] Count dispatched actions for rejected input.
- **Date range.** Open. Compare the two visible months and the opener size. [date_picker_story.rs:273](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L273-L283) · [date_picker_story.rs:278](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L278) · [date_picker_story.rs:280](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L280)
  - [x] The prefilled range stays at 8 through 12 March when the user edits the other range.
  - [x] Check the 7, 14, 30 and 90 day presets. Clear the range and select 29 February through 8 March.
- **Empty range.** Open. Check the initial prompt, size and incomplete state with a screen reader. [date_picker_story.rs:286](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L286-L296) · [date_picker_story.rs:291](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L291)
  - [x] A click on 29 February selects only the first date. A click on 2 March leaves Confirm unavailable.
  - [x] Select 3 March and confirm once. Cancel another draft with Escape. Focus returns to the opener.
  - [x] Apply each of the four presets and clear the range. The prompt reads “Range mode picker”. [date_picker_story.rs:293](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L293)
- **Year range.** Open. Compare the single month and check birthday selection with a pointer. [date_picker_story.rs:299](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L299-L309) · [date_picker_story.rs:304](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L304) · [date_picker_story.rs:306](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L306)
  - [x] Select birthday accepts 1 January 1927 and 31 December 2028. [date_picker_story.rs:308](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L308)
  - [x] Confirm rejects focus for 31 December 1926 and 1 January 2029.
  - [ ] Clear the birthday and verify the restored prompt.
- **Custom style.** Open. Compare the border, background, focus indicator and hit target. [date_picker_story.rs:312](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L312-L323) · [date_picker_story.rs:318](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L318)
  - [x] Without appearance accepts 10 March by keyboard at both widths. [date_picker_story.rs:321](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/date_picker_story.rs#L321)
- **Panel controls.** Open. Compare all eleven openers with the [size menu](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L580-L614).
  - [x] XSmall, Small, Medium and Large increase the measured default and plain opener heights together at both widths.
  - [x] A range selected in the filtered preview remains in the detail in both modes.
  - [ ] Check Back, reset, retained scroll position and spoken announcements. Apply the [finish rule](../../../checks/explorer-coverage/README.md#finish-rule).
