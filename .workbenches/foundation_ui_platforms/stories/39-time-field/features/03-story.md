# TimeField · Gallery story

<!-- kit-reference-start -->
## Kit reference for TimeField

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/time_field_story.rs`.

Page title — **TimeField**

Page description — “Edit a time of day segment by segment, on a 24-hour or 12-hour clock.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Up/Down change the selected segment; digits type it and move to the next. |
| With seconds | Set the precision to edit seconds as well. |
| 12-hour clock | An AM/PM segment follows the time; type a or p to set it. |
| Disabled | — |
| Invalid | Show a validation result from the owner. |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/79-timefield.jpg](../../../design/explorer-review/reference/light/79-timefield.jpg) | 1141 × 1399 | 239, 339, 427, 492, 580, 645, 714, 779, 867, 932 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 79-timefield](../../../design/explorer-review/reference/light/79-timefield.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| TimeField | 271 | 61 | 105 | 18 |
| Edit a time of day segment by segment, on a 24-hour or 12-hour clock. | 272 | 100 | 507 | 15 |
| Default | 272 | 192 | 51 | 12 |
| Up/Down change the selected segment; digits type it and move to the next. | 272 | 215 | 420 | 11 |
| With seconds | 272 | 380 | 97 | 12 |
| Set the precision to edit seconds as well. | 272 | 403 | 226 | 11 |
| 12-hour clock | 272 | 533 | 98 | 12 |
| Disabled | 272 | 686 | 61 | 12 |
| Invalid | 272 | 820 | 44 | 12 |
| Show a validation result from the owner. | 272 | 843 | 222 | 9 |

</details>

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `up` | Increment | Shared | `base/src/time_field.rs#L23` |
| `down` | Decrement | Shared | `base/src/time_field.rs#L24` |
| `left` | Select Left | Shared | `base/src/time_field.rs#L25` |
| `right` | Select Right | Shared | `base/src/time_field.rs#L26` |
| `tab` | Select Next Column | Shared | `base/src/time_field.rs#L27` |
| `shift-tab` | Select Prev Column | Shared | `base/src/time_field.rs#L28` |
| `backspace` | Delete | Shared | `base/src/time_field.rs#L29` |
| `delete` | Delete | Shared | `base/src/time_field.rs#L30` |

### Change the period without changing the minutes

Start at 09:30. With seconds adds 00. Up and Down adjust the active segment. Digits fill a segment and advance focus.
In the 12-hour example, a selects the morning period and p selects the afternoon period.

```gherkin
Rule: Changing the period preserves the minute segment
Scenario: Change the period without changing the minutes
  Given the 12-hour example shows 09:30 AM with the period selected
  When I type p
  Then the period changes to PM
  And the clock still shows 09:30
  And the active period has its own highlight inside the field focus ring
```

### Open TimeField from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/79-timefield.jpg)

The desktop sidebar places **TimeField** at position 79, counting Introduction as the first page.
Searching for `timefield` leaves only **TimeField**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

At Medium the five time values read “09:30”, “09:30:00”, “09:30 AM”, “09:30” and “09:30”.
Only the fourth field reports disabled. The fifth retains its value despite the error appearance.


### Edit through clock boundaries

These examples follow Kit `time_field.rs` and `time_field_story.rs`.
Only Default updates the report below the field. At opening it reads “Value: 09:30:00”.
Left and Right stop at the ends. A change of segment discards an unfinished digit pair.
Minutes and seconds wrap independently. The 12-hour clock changes period when the hour crosses noon or midnight.

```gherkin
Rule: Time editing validates and changes each segment independently
Scenario Outline: Step only the selected time segment
  Given <field> shows <before> with <segment> selected
  When I press <key>
  Then that field shows <after>
  And the report under Default reads <report>

  Examples:
    | field         | before   | segment | key  | after    | report          |
    | Default       | 09:59    | minutes | Up   | 09:00    | Value: 09:00:00 |
    | Default       | 00:30    | hours   | Down | 23:30    | Value: 23:30:00 |
    | With seconds  | 09:30:00 | seconds | Down | 09:30:59 | Value: 09:30:00 |
    | 12-hour clock | 11:30 AM | hours   | Up   | 12:30 PM | Value: 09:30:00 |
    | 12-hour clock | 11:30 PM | hours   | Up   | 12:30 AM | Value: 09:30:00 |

Scenario: Start again after an impossible hour pair
  Given I type 2 in the Default hour segment
  When I type 9
  Then the hour shows 09 because 29 falls outside the hour range
  And the selection advances to minutes
```

Start each row with a fresh page before setting the named field. A digit cannot set the period.
Use a or p with the period selected. Keep the field outline and selected segment visually distinct.


### Read simultaneous edits in the live Mac window

At 953 × 1038 pixels, the Medium fields share a center near x 604.
Their centers from top to bottom lie near y 272, 460, 613, 747 and 900.
The report sits below Default near y 312. All five frames measure 32 pixels high.

```gherkin
Rule: Time fields keep separate values across noon
Scenario: Keep separate edits while crossing noon
  Given entering 29 in Default hours leaves 09:30 with minutes highlighted
  And pressing Down on seconds changes With seconds to 09:30:59
  And the 12-hour clock shows 11:30 AM with hours selected
  When I press Up
  Then the clock reads 12:30 PM with the hour highlighted
  And the seconds row still reads 09:30:59
  And Default still reports Value: 09:30:00
  And Disabled stays muted and Invalid keeps its red edge
```

<!-- kit-reference-end -->

## Context

The Kit registers [TimeFieldStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L146) for TimeField. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: TimeField Gallery story

  Rule: The user can compare seconds and disabled input

    Scenario: Compare seconds and disabled input
      Given With seconds shows 09:30:00 and Disabled is visible
      When I increment the seconds segment
      Then With seconds shows 09:30:01 and Disabled stays at 09:30
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare seconds and disabled input | With seconds shows 09:30:01 and Disabled stays at 09:30. |

## Scope

Own the example setup and observation needed to compare seconds and disabled input. The base and themed features own reusable behavior.

## Laws

L1. The disabled example keeps its own value.

## Invariants

I1. A focus move preserves the time value.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Time fields | Colons separate segments. The 12-hour clock ends in AM in the capture. Disabled fades and Invalid has a red border. No clock or calendar symbol appears in the fields. |

### Light · Default, With seconds, 12-hour clock, Disabled, Invalid

[![Light · Default, With seconds, 12-hour clock, Disabled, Invalid](../../../design/explorer-review/reference/light/79-timefield.jpg)](../../../design/explorer-review/reference/light/79-timefield.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

Use the [section measurements and image links](../checks/04-acceptance/visuals.md) for each row.
Run the [19 gallery examples](../checks/04-acceptance/gallery.feature) in both modes.

- **Default.** Edit minutes with Up and Down. Type 14 in hours. Only this field updates the report.
- **With seconds.** Type 45 or step from 00 to 01. Preserve the other four times.
- **12-hour clock.** Type p then a in the period. Keep 09:30 throughout.
- **Disabled.** Reject focus and a pointer attempt followed by Up. Keep 09:30 and emit no change.
- **Invalid.** Start with a red border. Keep the border when minutes change to 31.
- **Panel controls.** Apply XSmall, Small, Medium and Large to all fields. Retain each edit.

## Glossary

AM means before noon. PM means after noon. XSmall means extra small.
