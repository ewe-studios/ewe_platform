# Radio gallery example

## Context

The Kit gallery registers [RadioStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L121) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- kit-reference-start -->
## Kit reference for Radio

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/radio_story.rs`.

Page title — **Radio**

Page description — “Choose one option from a set.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Delivery | Choose one option from a clearly described set. |
| Billing cycle | Horizontal groups work for short, related choices. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Check](../../../design/kit-icons/check.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/check.svg" width="24" height="24" alt="Check"> | Check | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/55-radio.jpg](../../../design/explorer-review/reference/light/55-radio.jpg) | 1141 × 1399 | 239, 404, 492, 542 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 55-radio](../../../design/explorer-review/reference/light/55-radio.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Radio | 272 | 61 | 60 | 18 |
| Choose one option from a set. | 272 | 100 | 216 | 15 |
| Delivery | 272 | 192 | 57 | 15 |
| Choose one option from a clearly described set. | 272 | 215 | 266 | 11 |
| Arrives the next business day. | 562 | 328 | 166 | 11 |
| Unavailable for this order. | 563 | 376 | 141 | 9 |
| Billing cycle | 272 | 445 | 84 | 15 |
| Horizontal groups work for short, related choices. | 272 | 468 | 275 | 11 |

</details>

### Keep billing and delivery separate

Standard delivery starts selected with “Arrives in 3–5 business days.” Express delivery says “Arrives the next business day.” Store pickup is unavailable.

[See the scenarios for Billing and delivery retain independent selections](#scenario-reference-1).

### Pointer and keyboard behavior

Down moves forward and Up moves back. Right moves forward in left-to-right layouts. Left moves forward in right-to-left layouts.
Wrap at both ends. Skip Store pickup. From Express delivery, Down therefore returns to Standard delivery.

### Open Radio from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/55-radio.jpg)

The desktop sidebar places **Radio** at position 55, counting Introduction as the first page.
Searching for `radio` leaves only **Radio**. Keep the heading and status name equal to the selected row.


### Live Kit observation on Mac

At Medium, each delivery circle measures 16 pixels. Centers sit at x=546 and y=265, 313 and 361.
The labels and descriptions start at x=562. Each description sits 20 pixels below its label.
Standard delivery shows a light check inside a dark circle. Express delivery shows an empty ring.
Store pickup uses muted text and a faint ring. Its description reads “Unavailable for this order.”
The billing circles align at y=518 with centers at x=546, 674 and 790.

[See the scenarios for A delivery change preserves the billing selection](#scenario-reference-2).


### Compare the circles and descriptions after selection

The live Medium example uses a 953 × 1038 light window.
The Delivery frame spans x 271–936 and y 239–404. Circle centers sit at x 452 and y 265, 313 and 361.
Each circle measures 16 pixels across. Align both lines of each option at x 468.
The Billing cycle frame spans x 271–936 and y 492–542. Its centers are (452, 518), (580, 518) and (696, 518).

[See the scenarios for The mark follows the selected delivery option](#scenario-reference-3).

The Mac reports six radio buttons. Store pickup is disabled. Only the two selected choices report selection.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Radio in the component gallery

  Rule: One size menu shows "Size: Medium"

    Scenario: Open Radio
      Given I have the component gallery open
      When I open Radio
      Then one size menu shows "Size: Medium"
      And Delivery shows exactly these choices vertically
        | Choice | Note | State |
        | Standard delivery | Arrives in 3–5 business days. | checked |
        | Express delivery | Arrives the next business day. | clear |
        | Store pickup | Unavailable for this order. | disabled and clear |
      And Billing cycle shows Monthly, Yearly and Lifetime horizontally with Yearly selected

  Rule: Express alone becomes selected and Yearly stays current

    Scenario: Choose Express delivery
      Given Standard delivery and Yearly are selected
      When I choose Express delivery
      Then Express alone becomes selected and Yearly stays current

  Rule: Express delivery and Yearly remain selected and pickup stays disabled and clear

    Scenario: Choose Store pickup
      Given Express delivery and Yearly are selected
      When I choose Store pickup
      Then Express delivery and Yearly remain selected and pickup stays disabled and clear

  Rule: Lifetime alone is checked in Billing cycle and Standard delivery stays selected

    Scenario: Choose Lifetime
      Given Standard delivery and Yearly are selected
      When I choose Lifetime
      Then Lifetime alone is checked in Billing cycle and Standard delivery stays selected

  Rule: The menu closes and the button reads "Size: XSmall"

    Scenario: Choose XSmall from Medium
      Given Express delivery and Monthly are the only checked choices
      And all six circles measure 16 pixels across
      And the open size menu lists XSmall, Small, Medium and Large with only Medium marked
      When I choose XSmall
      Then the menu closes and the button reads "Size: XSmall"
      And all six circles measure 12 pixels across
      And Express delivery and Monthly remain the only checked choices
      And Standard delivery shows “Arrives in 3–5 business days.”
      And Express delivery shows “Arrives the next business day.”
      And Store pickup stays disabled and clear with “Unavailable for this order.”

  Rule: The menu closes and the button reads "Size: Small"

    Scenario: Choose Small from XSmall
      Given Express delivery and Monthly are the only checked choices
      And all six circles measure 12 pixels across
      And the open size menu lists XSmall, Small, Medium and Large with only XSmall marked
      When I choose Small
      Then the menu closes and the button reads "Size: Small"
      And all six circles measure 14 pixels across
      And Express delivery and Monthly remain the only checked choices
      And Standard delivery shows “Arrives in 3–5 business days.”
      And Express delivery shows “Arrives the next business day.”
      And Store pickup stays disabled and clear with “Unavailable for this order.”

  Rule: The menu closes and the button reads "Size: Medium"

    Scenario: Choose Medium from Small
      Given Express delivery and Monthly are the only checked choices
      And all six circles measure 14 pixels across
      And the open size menu lists XSmall, Small, Medium and Large with only Small marked
      When I choose Medium
      Then the menu closes and the button reads "Size: Medium"
      And all six circles measure 16 pixels across
      And Express delivery and Monthly remain the only checked choices
      And Standard delivery shows “Arrives in 3–5 business days.”
      And Express delivery shows “Arrives the next business day.”
      And Store pickup stays disabled and clear with “Unavailable for this order.”

  Rule: The menu closes and the button reads "Size: Large"

    Scenario: Choose Large from Medium
      Given Express delivery and Monthly are the only checked choices
      And all six circles measure 16 pixels across
      And the open size menu lists XSmall, Small, Medium and Large with only Medium marked
      When I choose Large
      Then the menu closes and the button reads "Size: Large"
      And all six circles measure 18 pixels across
      And Express delivery and Monthly remain the only checked choices
      And Standard delivery shows “Arrives in 3–5 business days.”
      And Express delivery shows “Arrives the next business day.”
      And Store pickup stays disabled and clear with “Unavailable for this order.”

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Radio | Choose one option from a set. |
        | Delivery | Choose one option from a clearly described set. |
        | Billing cycle | Horizontal groups work for short, related choices. |
```

<!-- gallery-cases-end -->

```gherkin
Feature: Radio gallery example

  Rule: Each group keeps one independent choice at every size

    Scenario: Open Radio
      Given I have the component gallery open
      When I open Radio
      Then one size menu shows "Size: Medium"
      And Delivery shows exactly these choices vertically
        | Choice | Note | State |
        | Standard delivery | Arrives in 3–5 business days. | checked |
        | Express delivery | Arrives the next business day. | clear |
        | Store pickup | Unavailable for this order. | disabled and clear |
      And Billing cycle shows Monthly, Yearly and Lifetime horizontally with Yearly selected

    Scenario: Choose Express delivery
      Given Standard delivery and Yearly are selected
      When I choose Express delivery
      Then Express alone becomes selected and Yearly stays current

    Scenario: Choose Store pickup
      Given Express delivery and Yearly are selected
      When I choose Store pickup
      Then Express delivery and Yearly remain selected and pickup stays disabled and clear

    Scenario: Choose Lifetime
      Given Standard delivery and Yearly are selected
      When I choose Lifetime
      Then Lifetime alone is checked in Billing cycle and Standard delivery stays selected

    Scenario: Choose XSmall from Medium
      Given Express delivery and Monthly are the only checked choices
      And all six circles measure 16 pixels across
      And the open size menu lists XSmall, Small, Medium and Large with only Medium marked
      When I choose XSmall
      Then the menu closes and the button reads "Size: XSmall"
      And all six circles measure 12 pixels across
      And Express delivery and Monthly remain the only checked choices
      And Standard delivery shows “Arrives in 3–5 business days.”
      And Express delivery shows “Arrives the next business day.”
      And Store pickup stays disabled and clear with “Unavailable for this order.”

    Scenario: Choose Small from XSmall
      Given Express delivery and Monthly are the only checked choices
      And all six circles measure 12 pixels across
      And the open size menu lists XSmall, Small, Medium and Large with only XSmall marked
      When I choose Small
      Then the menu closes and the button reads "Size: Small"
      And all six circles measure 14 pixels across
      And Express delivery and Monthly remain the only checked choices
      And Standard delivery shows “Arrives in 3–5 business days.”
      And Express delivery shows “Arrives the next business day.”
      And Store pickup stays disabled and clear with “Unavailable for this order.”

    Scenario: Choose Medium from Small
      Given Express delivery and Monthly are the only checked choices
      And all six circles measure 14 pixels across
      And the open size menu lists XSmall, Small, Medium and Large with only Small marked
      When I choose Medium
      Then the menu closes and the button reads "Size: Medium"
      And all six circles measure 16 pixels across
      And Express delivery and Monthly remain the only checked choices
      And Standard delivery shows “Arrives in 3–5 business days.”
      And Express delivery shows “Arrives the next business day.”
      And Store pickup stays disabled and clear with “Unavailable for this order.”

    Scenario: Choose Large from Medium
      Given Express delivery and Monthly are the only checked choices
      And all six circles measure 16 pixels across
      And the open size menu lists XSmall, Small, Medium and Large with only Medium marked
      When I choose Large
      Then the menu closes and the button reads "Size: Large"
      And all six circles measure 18 pixels across
      And Express delivery and Monthly remain the only checked choices
      And Standard delivery shows “Arrives in 3–5 business days.”
      And Express delivery shows “Arrives the next business day.”
      And Store pickup stays disabled and clear with “Unavailable for this order.”

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Radio | Choose one option from a set. |
        | Delivery | Choose one option from a clearly described set. |
        | Billing cycle | Horizontal groups work for short, related choices. |
```

<a id="scenario-reference-1"></a>

### Kit reference – Billing and delivery retain independent selections

```gherkin
Rule: Billing and delivery retain independent selections
Scenario: Keep billing and delivery separate
  Given Yearly and Standard delivery are selected
  When I choose Express delivery
  Then Standard delivery clears
  And Yearly remains selected
  And Store pickup stays disabled
```

<a id="scenario-reference-2"></a>

### Kit reference – A delivery change preserves the billing selection

```gherkin
Rule: A delivery change preserves the billing selection
Scenario: Change delivery without changing billing
  Given Standard delivery and Yearly show checks
  When I click the Express delivery label
  Then Express delivery shows the only delivery check
  And Store pickup remains disabled
  And Yearly still shows the only billing check
```

<a id="scenario-reference-3"></a>

### Kit reference – The mark follows the selected delivery option

```gherkin
Rule: The mark follows the selected delivery option
Scenario: Read the mark after choosing the next business day
  Given Standard delivery and Yearly have dark circles with light check marks
  When I choose Express delivery
  Then the second circle contains a light check mark on a dark fill
  And the first circle becomes an empty outline
  And “Arrives the next business day.” remains directly below Express delivery
  And Store pickup and “Unavailable for this order.” remain muted
  And Yearly retains its check mark between Monthly and Lifetime
```

## Verbs (actions)

I open Radio, read the descriptions, select delivery and billing choices, try Store pickup and change size.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

An enabled choice replaces only its group’s selection. Changing size keeps both selections.

## Invariants

Store pickup cannot replace the current choice while it is disabled.

## Kit sections and images

[Measured section anchors, sizes and negative checks](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Delivery and Billing cycle | A contrasting Check appears inside the filled primary circle before Standard delivery and Yearly. Selecting another enabled label moves only that group’s Check. Store pickup stays faint. |

### Light · Delivery, Billing cycle

[![Light · Delivery, Billing cycle](../../../design/explorer-review/reference/light/55-radio.jpg)](../../../design/explorer-review/reference/light/55-radio.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Delivery.** uses three vertical choices. The descriptions explain delivery times and pickup availability. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/radio_story.rs#L68-L118)
- **Billing cycle.** uses three horizontal choices. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/radio_story.rs#L121-L141)
