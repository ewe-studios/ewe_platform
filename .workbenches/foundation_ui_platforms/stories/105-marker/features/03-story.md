# Feature: Marker — Story

## Context

This example tracks the status text and busy state. Kit registers `MarkerStory` for this panel. Compare the spinner with the moving text highlight. Check the information symbol, centered notice, Retry and Open draft.

<!-- kit-reference-start -->
## Kit reference for Marker

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/marker_story.rs`.

Page title — **Marker**

Page description — “A compact row for conversation status, notifications, and separators.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Variants | Choose a plain row, a centered separator, or a bordered boundary. |
| Alignment | Center a system notice or trail a delivery state; Separator centers by default. |
| Status | Compose icons, spinners, and labels without a fixed status model. |
| With icon | Icons can communicate sender activity, notices, and saved items. |
| Loading styles | Choose a spinner or a sweeping, ChatGPT-style text shimmer. |
| Shimmer settings | Customize timing, highlight width, direction, and playback independently. |
| Separator | Place a conversation boundary between two semantic lines. |
| Border | Use a bottom edge for an unread or section boundary. |
| Links and buttons | Keep external destinations and in-app commands semantically distinct. |
| Custom style | Caller refinements can replace spacing, color, and surface. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Info](../../../design/kit-icons/info.svg) · [CircleCheck](../../../design/kit-icons/circle-check.svg) · [Bell](../../../design/kit-icons/bell.svg) · [Star](../../../design/kit-icons/star.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/info.svg" width="24" height="24" alt="Info"> | Info | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/circle-check.svg" width="24" height="24" alt="CircleCheck"> | CircleCheck | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/bell.svg" width="24" height="24" alt="Bell"> | Bell | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/star.svg" width="24" height="24" alt="Star"> | Star | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/44-marker.jpg](../../../design/explorer-review/reference/light/44-marker.jpg) | 1141 × 1399 | 203, 340, 432, 672, 764, 917, 1009, 1129, 1221 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 44-marker](../../../design/explorer-review/reference/light/44-marker.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Marker | 272 | 61 | 75 | 18 |
| Variants | 271 | 156 | 58 | 12 |
| Choose a plain row, a centered separator, or a bordered boundary. | 272 | 179 | 372 | 11 |
| Plain status update | 359 | 225 | 122 | 13 |
| Earlier messages | 644 | 262 | 108 | 14 |
| Unread messages | 359 | 299 | 114 | 14 |
| Alignment | 271 | 384 | 73 | 16 |
| Leading by default | 359 | 454 | 118 | 14 |
| The answer was stopped before it finished. Edit the question or ask again, and a long notice wraps | 380 | 520 | 632 | 14 |
| around its center. | 642 | 541 | 111 | 11 |
| Delivered | 978 | 607 | 59 | 11 |
| Status | 272 | 717 | 45 | 12 |
| Compose icons, spinners, and labels without a fixed status model. | 272 | 740 | 368 | 11 |
| With icon | 272 | 961 | 66 | 13 |
| No icon is required | 359 | 1097 | 119 | 13 |
| Loading styles | 272 | 1173 | 103 | 16 |
| Choose a spinner or a sweeping, ChatGPT-style text shimmer. | 272 | 1197 | 348 | 11 |
| Custom color, width, and direction | 359 | 1354 | 219 | 14 |

</details>

### Distinguish sweep speed from width

The custom highlight uses a three-second sweep and a relative half-width of 0.45. Faster highlight sweep takes 900 milliseconds. Wider highlight band uses 0.55.

[See the scenarios for The faster highlight repeats every 900 milliseconds while the text and separator stay fixed](#scenario-reference-1).

### Open Marker from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/44-marker.jpg)

The desktop sidebar places **Marker** at position 44, counting Introduction as the first page.
Searching for `marker` leaves only **Marker**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

The two named actions are Retry and Open draft, in that order.


### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Alignment, short notice | Messages are end-to-end encrypted |
| Alignment, long notice | The answer was stopped before it finished. Edit the question or ask again, and a long notice wraps around its center. |
| Alignment, failure | The message could not be sent. |
| Status, delivery failure | Message could not be delivered |
| Loading styles | shadcn/ui · Loading messages… |
| Loading styles | ChatGPT · Thinking |
| Shimmer settings, direction | Right-to-left sweep |
| Shimmer settings, color | Semantic primary highlight |
| Shimmer settings, single pass | Play the highlight once |
| Shimmer settings, off | Loading is disabled |
| Border | New replies since your last visit |
| Links and buttons, link | Open the component documentation |
| Links and buttons, draft | A saved draft is ready |


### Separate the shimmer sample from the marker

The muted line “Reusable shimmer without a Marker” follows “Custom color, width, and direction”.
Keep this independent animated line before Shimmer settings. It has no marker symbol.


### Follow the lower Marker examples

Read six separate settings from “Faster highlight sweep” through “Loading is disabled”.
Today divides two rules. The next divider adds a star before Pinned messages.
The unread count and reply line have separate bottom edges.
An information circle precedes the underlined documentation link.
An outline star precedes “A saved draft is ready”. Open draft sits to its right.
The last strip shows an outline star and “Pinned message” on a rounded accent surface.
Only the divider uses the plural “Pinned messages”.

![Six settings precede the two dividers.](../../../design/explorer-review/reference/states/44-marker-settings.jpg)

![Border, Links and buttons, and Custom style follow the dividers.](../../../design/explorer-review/reference/states/44-marker-end.jpg)

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Marker in the component gallery

  Background:
    Given I use the English gallery in each of Local and signed Server modes

  Rule: Plain status update, Earlier messages and Unread messages demonstrate plain, centered and bordered rows

    Scenario: Open Marker
      Given I have the component gallery open
      When I open Marker
      Then Plain status update, Earlier messages and Unread messages demonstrate plain, centered and bordered rows
      And Alignment shows leading text, a centered encryption notice and Retry beside the failure
      And Delivered and Today trail with only a preceding line for Today
      And the centered long answer wraps between encryption and failed send

  Rule: Online uses success CircleCheck and Alice is typing… uses an extra-small Spinner

    Scenario: Read the four states
      Given Status is visible
      When I read the four states
      Then Online uses success CircleCheck and Alice is typing… uses an extra-small Spinner
      And Unread notifications uses Bell and Message could not be delivered uses danger Info
      And Default Light uses these colors for the label and its icon
        | Label | Color |
        | Online | #22c55e |
        | Alice is typing… | #737373 |
        | Unread notifications | #737373 |
        | Message could not be delivered | #ef4444 |
      And the four row centers are 33 pixels apart at the reference size

  Rule: Conversation details updated and Pinned for your team use Info and Star respectively and No icon is required has none

    Scenario: Compare With icon
      Given the icon examples are visible
      When I compare With icon
      Then Conversation details updated and Pinned for your team use Info and Star respectively and No icon is required has none

  Rule: “shadcn/ui · Loading messages…” has a spinner and “ChatGPT · Thinking” has a moving highlight

    Scenario: Compare loading indicators
      Given Loading styles is visible
      And Reduce Motion is off
      When I compare loading indicators
      Then “shadcn/ui · Loading messages…” has a spinner and “ChatGPT · Thinking” has a moving highlight
      And an Info symbol precedes 正在探索 4 个文件… during motion
      And the custom primary sweep runs in reverse for 3 seconds with half-width 45%
      And “Custom color, width, and direction” precedes “Reusable shimmer without a Marker”

  Rule: The faster sweep takes 900 milliseconds and the wider half-width spans 55% instead of 30%

    Scenario: Compare sweeps
      Given Shimmer settings is visible
      And Reduce Motion is off
      When I compare sweeps
      Then the faster sweep takes 900 milliseconds and the wider half-width spans 55% instead of 30%
      And the reverse example moves right to left and the primary example uses the primary color

  Rule: The one-time and disabled rows stay still while the repeating example moves

    Scenario: Continue observing playback
      Given the one-time highlight has completed
      And Reduce Motion is off
      When I continue observing playback
      Then the one-time and disabled rows stay still while the repeating example moves

  Rule: Today sits between equal lines and Star precedes Pinned messages between primary lines at 35% opacity

    Scenario: Read Separator and Border
      Given the boundaries are visible
      When I read Separator and Border
      Then Today sits between equal lines and Star precedes Pinned messages between primary lines at 35% opacity
      And 3 unread messages has a default bottom edge only
      And New replies since your last visit has only a bottom edge at 40% primary opacity

  Rule: The documentation link targets https://gpui-kit.com/ and Open draft belongs to A saved draft is ready

    Scenario: Read Links and buttons
      Given the final examples are visible
      When I read Links and buttons
      Then the documentation link targets https://gpui-kit.com/ and Open draft belongs to A saved draft is ready
      And an information circle precedes the underlined link
      And an outline star precedes “A saved draft is ready” on the next row

  Rule: The failed send stays visible without opening an external address

    Scenario: Retry a failed send
      Given Alignment shows “The message could not be sent.” beside Retry
      When I choose Retry
      Then the failed send stays visible without opening an external address

  Rule: The draft row stays visible without opening an external address

    Scenario: Choose Open draft
      Given “A saved draft is ready” appears beside Open draft
      When I choose Open draft
      Then the draft row stays visible without opening an external address

  Rule: An outline star precedes “Pinned message” at the left

    Scenario: Read the last strip
      Given Custom style follows Links and buttons
      When I inspect the accent strip
      Then an outline star precedes “Pinned message” at the left
      And the rounded strip has no divider lines

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | A compact row for conversation status, notifications, and separators. |
        | Variants | Choose a plain row, a centered separator, or a bordered boundary. |
        | Alignment | Center a system notice or trail a delivery state; Separator centers by default. |
        | Status | Compose icons, spinners, and labels without a fixed status model. |
        | With icon | Icons can communicate sender activity, notices, and saved items. |
        | Loading styles | Choose a spinner or a sweeping, ChatGPT-style text shimmer. |
        | Shimmer settings | Customize timing, highlight width, direction, and playback independently. |
        | Separator | Place a conversation boundary between two semantic lines. |
        | Border | Use a bottom edge for an unread or section boundary. |
        | Links and buttons | Keep external destinations and in-app commands semantically distinct. |
        | Custom style | Caller refinements can replace spacing, color, and surface. |

  Rule: Alignment offers Retry beside the failed send and Status shows red Info without Retry

    Scenario: Compare Alignment with Status
      Given the two failure examples are visible
      When I compare Alignment with Status
      Then Alignment offers Retry beside the failed send and Status shows red Info without Retry

  Rule: The fourth row reads Custom color, width, and direction

    Scenario: Inspect the loading crop and continue below it
      Given the loading treatments are visible
      When I compare the light capture with the full section
      Then the fourth row reads Custom color, width, and direction
      And Reusable shimmer without a Marker follows it outside the capture

  Rule: The rows appear in this order

    Scenario: Read the shimmer examples in order
      Given Shimmer settings is visible
      When I read the examples from top to bottom
      Then the rows appear in this order
        | Position | Label |
        | 1 | Faster highlight sweep |
        | 2 | Wider highlight band |
        | 3 | Right-to-left sweep |
        | 4 | Semantic primary highlight |
        | 5 | Play the highlight once |
        | 6 | Loading is disabled |

  Rule: “ChatGPT · Thinking” stays readable without a moving highlight

    Scenario: Read the loading text with reduced motion
      Given Reduce Motion is on
      When I open Marker
      Then “ChatGPT · Thinking” stays readable without a moving highlight
```

<!-- gallery-cases-end -->

```gherkin
Feature: Read a delivery status

  Rule: The caller supplies the adjacent action

    Scenario: B4 — I inspect the failed delivery notice
      Given the Alignment section contains a delivery failure
      When I inspect the failed delivery notice
      Then Retry appears beside the failure text

    Scenario: B5 — I inspect Delivered
      Given the Alignment section is open
      When I inspect Delivered
      Then the status sits at the trailing edge
```

<a id="scenario-reference-1"></a>

### Kit reference – The faster highlight repeats every 900 milliseconds while the text and separator stay fixed

```gherkin
Rule: The faster highlight repeats every 900 milliseconds while the text and separator stay fixed
Scenario: Distinguish sweep speed from width
  Given the animated markers are visible
  When I follow the highlight across the faster example
  Then the band repeats after 900 milliseconds
  And the text and separator stay stationary
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I inspect the failed delivery notice | Retry appears beside the failure text |
| B5 | I inspect Delivered | the status sits at the trailing edge |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. The caller supplies the adjacent action.

## Invariants

I1. Loading decoration never replaces the message.
I2. Repeating an observation leaves the status text and busy state unchanged.

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Alignment and Status | Info leads the centered encryption notice. Green CircleCheck leads Online. A small Spinner precedes Alice is typing…. Bell leads Unread notifications. Red Info leads the failure. |
| With icon and Loading styles | Info leads Conversation details updated. Star leads Pinned for your team. No icon is required has none. Loading messages… spins. Thinking shimmers. Info remains before 正在探索 4 个文件…. |
| Separator and Border | Star leads Pinned messages between lines. Info leads 3 unread messages above the border. |
| Links and buttons and Custom style | Info leads the documentation link. Star leads the saved draft before Open draft. Pinned message uses Star in the accent foreground. |

### Light · Variants, Alignment, Status, With icon, Loading styles

[![Light · Variants, Alignment, Status, With icon, Loading styles](../../../design/explorer-review/reference/light/44-marker.jpg)](../../../design/explorer-review/reference/light/44-marker.jpg)

<!-- end Kit sections -->

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

### Named acceptance checks

[Explorer sections](../../../checks/explorer-coverage/06-visuals.md#marker) · [Reference images](../research/01-source.md#reference-images)

Record the actual observation and capture for each row in Local and signed Server modes.
Compare preview and detail. Report any missing example separately.
The observations below define expectations. They do not report product results.

| Named check | Expected observation | Source |
| --- | --- | --- |
| 01 Variants | Compare the plain notice, Earlier messages and Unread messages. Only the last has a bottom edge. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L61-L78) |
| 02 Alignment | Read the centered failure notice. Retry stays beside it and Delivered sits at the end. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L81-L118) |
| 03 Status | Compare Online, typing, unread and failure notices. Each retains its own status text. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L121-L149) |
| 04 With icon | Compare the update and pinned notices with the plain notice. Only the first two include symbols. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L152-L169) |
| 05 Loading styles | Compare spinner and moving highlight examples. The information symbol stays visible with its highlighted text. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L172-L214) |
| 06 Shimmer settings | Run the single highlight. It stops after one sweep. The disabled example remains still. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L217-L268) |
| 07 Separator | Read Today and Pinned messages. Divider lines separate the labels from adjacent content. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L271-L289) |
| 08 Border | Inspect the notices with bottom edges. The first identifies three unread messages. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L292-L310) |
| 09 Links and buttons | Find the documentation link and the saved draft. Open draft appears beside the draft message. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L313-L341) |
| 10 Custom style | Inspect Pinned message. A star appears inside the rounded notice. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/marker_story.rs#L344-L356) |

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

[Section measurements and limits](../checks/04-acceptance/visuals.md) · [Light Kit image](../../../design/explorer-review/reference/light/44-marker.jpg)

Run all 13 [gallery cases](#scenarios) in both modes.
Compare ten sections and 34 rows. Keep Retry with the failed send only.
The Status failure has no action. Neither button has a Kit callback.
The loading examples appear together. Exclude Project files, Start loading and reset controls from detail.
