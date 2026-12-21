# HoverCard — Gallery acceptance

## Context

Kit registers `HoverCardStory` for this component. Check all five sections against the [measured Kit layout](../checks/04-acceptance/visuals.md). These scenarios describe proposed Foundation outcomes.

## Actions

Hover for documentation opened a card above the page. I scroll inside the card. Check that I can read the remaining documentation without moving the parent page.

## Scope

The gallery connects the example to user input. It leaves the application data under application control.

## Laws

- L1. I scroll inside the card. I can read the remaining documentation without moving the parent page.
- L2. When I leave a slow trigger before its opening delay expires, no card appears after the delay.

- L3. All eleven triggers start closed. Only the hovered example opens.
- L4. Each card keeps its text and anchor through the crossing. Leaving both regions starts the close delay.

## Invariants

- I1. The card owns its own scroll position.

<!-- kit-reference-start -->
## Kit reference for HoverCard

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/hover_card_story.rs`.

Page title — **HoverCard**

Page description — “A hover card displays content when hovering over a trigger element, with configurable delays.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Shows supporting information without changing the current view. |
| Rich Content | Cards can contain avatars, typography, and structured details. |
| Long Content | Bound the body and give the overflow one scroll owner, so a long card keeps its footprint. |
| Timing | Open and close delays can match the interaction context. |
| Position | Content can anchor to each side of its trigger. |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/33-hovercard.jpg](../../../design/explorer-review/reference/light/33-hovercard.jpg) | 1141 × 1399 | 203, 259, 359, 418, 518, 604, 704, 769, 869, 982 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 33-hovercard](../../../design/explorer-review/reference/light/33-hovercard.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| HoverCard | 272 | 61 | 115 | 18 |
| Default | 272 | 156 | 51 | 12 |
| Hover over me | 652 | 227 | 92 | 10 |
| Rich Content | 272 | 312 | 92 | 12 |
| Cards can contain avatars, typography, and structured details. | 272 | 335 | 346 | 11 |
| Long Content | 272 | 471 | 97 | 15 |
| Bound the body and give the overflow one scroll owner, so a long card keeps its footprint. | 272 | 494 | 501 | 11 |
| Hover for documentation | 608 | 541 | 179 | 13 |
| Scroll inside the card for the rest | 606 | 574 | 183 | 9 |
| Timing | 272 | 657 | 47 | 15 |
| Open and close delays can match the interaction context. | 272 | 680 | 320 | 11 |
| Fast Open (200ms) | 549 | 731 | 122 | 14 |
| Slow Open (1000ms) | 712 | 731 | 133 | 14 |
| Position | 272 | 822 | 56 | 12 |
| Content can anchor to each side of its trigger. | 272 | 845 | 255 | 11 |
| Top Left | 566 | 896 | 53 | 14 |
| Top Right | 767 | 896 | 61 | 14 |
| Top Center | 657 | 897 | 71 | 13 |
| Bottom Left | 532 | 944 | 75 | 11 |
| Bottom Right | 780 | 944 | 83 | 14 |
| Bottom Center | 647 | 945 | 93 | 10 |

</details>

### Cancel an early pointer visit

The default opening and closing delays are 600 and 300 milliseconds. Fast Open uses 200 and 100 milliseconds.
Slow uses one second and half a second. Measure opening from entry and closing from departure.

[See the scenarios for Leaving before the delay cancels the hover card](#scenario-reference-1).

### Open HoverCard from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/33-hovercard.jpg)

The desktop sidebar places **HoverCard** at position 33, counting Introduction as the first page.
Searching for `hovercard` leaves only **HoverCard**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

The first timed buttons say Fast Open (200ms) and Slow Open (1000ms). The placement buttons use Top then Bottom, each with Left, Center and Right.

### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Default, heading | This is a hover card |
| Default, body | You can display rich content when hovering over a trigger element. |
| Rich Content, trigger | @huacnlee |
| Rich Content, profile | Jason Lee |
| Rich Content, description | The author of GPUI Component. |
| Rich Content, text after name |  to see their profile |
| Long Content, signature | pub fn open_delay(self, delay: Duration) -> Self |
| Long Content, before link | See |
| Timing, short delay | This hover card opens after 200ms |
| Timing, long delay | This hover card opens after 1000ms |
| Position, upper left | Positioned at Top Left |
| Position, upper center | Positioned at Top Center |
| Position, upper right | Positioned at Top Right |
| Position, lower left | Positioned at Bottom Left |
| Position, lower center | Positioned at Bottom Center |
| Position, lower right | Positioned at Bottom Right |

The two Timing examples have delays of 200 and 1000 milliseconds.
Each Position example names its own placement. Read the top row from left to right before the bottom row.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: HoverCard in the component gallery

  Rule: Default, Rich Content, Long Content, Timing and Position appear in order with all cards closed

    Scenario: Open HoverCard
      Given I have the component gallery open
      When I open HoverCard
      Then Default, Rich Content, Long Content, Timing and Position appear in order with all cards closed

  Rule: The card reads This is a hover card

    Scenario: Hover over Hover over me
      Given the default trigger is visible
      When I hover over Hover over me
      Then the card reads This is a hover card
      And the body reads You can display rich content when hovering over a trigger element.
      And the content spans 450 pixels and the page stays in place

  Rule: The portrait, Jason Lee, @huacnlee and The author of GPUI Component. appear together

    Scenario: Hover over @huacnlee
      Given hovering over each plain phrase for 601 milliseconds leaves the profile closed
      When I hover over @huacnlee
      Then the portrait, Jason Lee, @huacnlee and The author of GPUI Component. appear together

  Rule: See API reference becomes visible inside the same 440 by 180 pixel area

    Scenario: Scroll inside the card
      Given the documentation card is open
      When I scroll inside the card
      Then See API reference becomes visible inside the same 440 by 180 pixel area
      And the signature scrolls out of view and the page behind it stays still

  Rule: The 200-millisecond card appears

    Scenario: Hover for 300 milliseconds on Fast Open
      Given the timing controls are idle
      When I hover for 300 milliseconds on Fast Open
      Then the 200-millisecond card appears

  Rule: The slow card remains closed through the original 1000 millisecond deadline

    Scenario: Hover for 300 milliseconds on Slow Open
      Given the timing controls are idle
      When I leave Slow Open after 300 milliseconds of hover
      Then the slow card remains closed through the original 1000 millisecond deadline

  Rule: The 1000-millisecond card appears

    Scenario: Keep the pointer there for one second
      Given the slow trigger has focus from the pointer
      When I keep the pointer there for one second in total
      Then the 1000-millisecond card appears

  Rule: The default card stays open through 299 milliseconds and closes at 300 milliseconds

    Scenario: Move outside both
      Given I moved into the default card and it stayed open for 301 milliseconds
      When I move outside both
      Then the default card stays open through 299 milliseconds and closes at 300 milliseconds

  Rule: Top Left, Top Center and Top Right form one row with their Bottom counterparts below

    Scenario: Inspect Position
      Given the six placement triggers have room on all sides
      When I inspect Position
      Then Top Left, Top Center and Top Right form one row with their Bottom counterparts below

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | A hover card displays content when hovering over a trigger element, with configurable delays. |
        | Default | Shows supporting information without changing the current view. |
        | Rich Content | Cards can contain avatars, typography, and structured details. |
        | Long Content | Bound the body and give the overflow one scroll owner, so a long card keeps its footprint. |
        | Timing | Open and close delays can match the interaction context. |
        | Position | Content can anchor to each side of its trigger. |

  Rule: The card reads This hover card opens after 200ms

    Scenario: Hover over Fast Open for 200 milliseconds
      Given the pointer rests outside Fast Open
      When I hover over Fast Open for 200 milliseconds
      Then the card reads This hover card opens after 200ms

  Rule: The fast card closes

    Scenario: Leave the fast trigger and card for 100 milliseconds
      Given the fast card is open
      When I leave the fast trigger and card for 100 milliseconds
      Then the fast card closes

  Rule: The card reads This hover card opens after 1000ms

    Scenario: Hover over Slow Open for one second
      Given the pointer rests outside Slow Open
      When I hover over Slow Open for one second
      Then the card reads This hover card opens after 1000ms

  Rule: The slow card closes

    Scenario: Leave the slow trigger and card for 500 milliseconds
      Given the slow card is open
      When I leave the slow trigger and card for 500 milliseconds
      Then the slow card closes

  Rule: The card remains open after 301 milliseconds with the same profile and bounds

    Scenario: Move the pointer into its content
      Given the profile card is open
      When I move the pointer into its content
      Then the card remains open after 301 milliseconds with the same profile and bounds

  Rule: Positioned at Top Left appears four pixels below the trigger, aligned left

    Scenario: Hover over Top Left
      Given the placement examples have room on every side
      When I hover over Top Left
      Then Positioned at Top Left appears four pixels below the trigger, aligned left

  Rule: Positioned at Top Center appears four pixels below the trigger, centered

    Scenario: Hover over Top Center
      Given the placement examples have room on every side
      When I hover over Top Center
      Then Positioned at Top Center appears four pixels below the trigger, centered

  Rule: Positioned at Top Right appears four pixels below the trigger, aligned right

    Scenario: Hover over Top Right
      Given the placement examples have room on every side
      When I hover over Top Right
      Then Positioned at Top Right appears four pixels below the trigger, aligned right

  Rule: Positioned at Bottom Left appears four pixels above the trigger, aligned left

    Scenario: Hover over Bottom Left
      Given the placement examples have room on every side
      When I hover over Bottom Left
      Then Positioned at Bottom Left appears four pixels above the trigger, aligned left

  Rule: Positioned at Bottom Center appears four pixels above the trigger, centered

    Scenario: Hover over Bottom Center
      Given the placement examples have room on every side
      When I hover over Bottom Center
      Then Positioned at Bottom Center appears four pixels above the trigger, centered

  Rule: Positioned at Bottom Right appears four pixels above the trigger, aligned right

    Scenario: Hover over Bottom Right
      Given the placement examples have room on every side
      When I hover over Bottom Right
      Then Positioned at Bottom Right appears four pixels above the trigger, aligned right

  Rule: “Fast Open (200ms)” precedes “Slow Open (1000ms)”

    Scenario: Read both delay labels
      Given Timing is visible
      When I read its triggers from left to right
      Then “Fast Open (200ms)” precedes “Slow Open (1000ms)”
```

<!-- gallery-cases-end -->

```gherkin
Feature: HoverCard — Gallery acceptance
  Rule: The card owns its own scroll position
    Scenario: Read a long preview
      Given Hover for documentation opened a card above the page
      When I scroll inside the card
      Then I can read the remaining documentation without moving the parent page

    Scenario: The slow trigger is idle
      Given the slow trigger is idle
      When I leave a slow trigger before its opening delay expires
      Then no card appears after the delay
```

<a id="scenario-reference-1"></a>

### Kit reference – Leaving before the delay cancels the hover card

```gherkin
Rule: Leaving before the delay cancels the hover card
Scenario: Cancel an early pointer visit
  Given no card is open
  When I leave the slow trigger after half a second
  Then the card stays closed even after the original opening time
```

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Hover triggers | The triggers use text alone. Verify the six placement labels separately from the card content. |

### Light · Default, Rich Content, Long Content, Timing, Position

[![Light · Default, Rich Content, Long Content, Timing, Position](../../../design/explorer-review/reference/light/33-hovercard.jpg)](../../../design/explorer-review/reference/light/33-hovercard.jpg)

<!-- end Kit sections -->

## Verification

Run the desktop cases in Local and in-process Server modes.
Verify the external signed Server separately. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Default | The pointer can enter the open card. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L42-L71) |
| Rich Content | The avatar and account name describe the same profile. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L75-L112) |
| Long Content | The final line scrolls independently of the page. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L122-L189) |
| Timing | The fast card opens before the slow card for equal dwell time. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L194-L214) |
| Position | Top anchors open below. Bottom anchors open above. Check left, center and right alignment. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/hover_card_story.rs#L219-L272) |
