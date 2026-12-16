# Calendar · Gallery story

## Context

The Kit registers [CalendarStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L77) for Calendar. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: Calendar Gallery story

  Rule: The user can navigate the three-month calendar

    Scenario: Navigate the three-month calendar
      Given the Multiple months example has scrolled from February to April
      When I select the first available day in April
      Then the selected day is shown in April and other examples keep their own selections
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Navigate the three-month calendar | The selected day is shown in April and other examples keep their own selections. |

## Scope

Own the example setup and observation needed to navigate the three-month calendar. The base and themed features own reusable behavior.

## Laws

L1. Selecting a day in one example preserves the others.

## Invariants

I1. Rejected selection leaves the accepted date intact.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Calendar navigation | Place ChevronLeft and ChevronRight on the month navigation controls. Reverse them for right-to-left layout. Preserve disabled dates separately from navigation. |

### Light · Single month, Multiple months, Disabled dates

[![Light · Single month, Multiple months, Disabled dates](../../../design/explorer-review/reference/light/11-calendar.jpg)](../../../design/explorer-review/reference/light/11-calendar.jpg)

### Dark · Single month, Multiple months, Disabled dates

[![Dark · Single month, Multiple months, Disabled dates](../../../design/explorer-review/reference/dark/11-calendar.jpg)](../../../design/explorer-review/reference/dark/11-calendar.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Single month.** Recorded as verified. Select a valid date in a standalone one-month calendar. Verify selection, reset, focus and Back. [Passing single-month test](https://github.com/ewe-studios/ewe_platform/blob/428342b6c0b55fe3a073c70ad04f61d7e0e057c5/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L717-L747). [calendar_story.rs:66](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/calendar_story.rs#L66-L69)
- **Multiple months.** Recorded as verified. Reach the third month through horizontal scrolling. Select one date. Verify independent selection, reset and wheel axes. [Passing three-month test](https://github.com/ewe-studios/ewe_platform/blob/428342b6c0b55fe3a073c70ad04f61d7e0e057c5/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L750-L828). [calendar_story.rs:72](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/calendar_story.rs#L72-L80)
  - [x] **Three-month configuration.** The configured count maps to February, March and April. The [layout test](https://github.com/ewe-studios/ewe_platform/blob/428342b6c0b55fe3a073c70ad04f61d7e0e057c5/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L670-L714) checks both viewports.
- **Disabled dates.** Recorded as verified. Test recurring disabled Sundays, Wednesdays, and Saturdays by pointer and keyboard. Keep the accepted date unchanged. [Passing recurring-date test](https://github.com/ewe-studios/ewe_platform/blob/428342b6c0b55fe3a073c70ad04f61d7e0e057c5/backends/foundation_ui/examples/component_explorer/tests/desktop_headless/settings_forms.rs#L831-L870). [calendar_story.rs:83](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/calendar_story.rs#L83-L86)
  - [x] Try each configured recurring rule independently. The test rejects all three weekdays in two weeks. Arrow input skips Wednesday and both weekend days. [calendar_story.rs:44](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/calendar_story.rs#L44)
- **Panel controls.** Open. Previous and next month, month selection, and year selection remain open. See [issue 2435](https://github.com/ewe-studios/ewe_platform/issues/2435).
