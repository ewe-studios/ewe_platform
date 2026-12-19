# Stepper gallery example

## Context

The Kit gallery registers [StepperStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L139) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- kit-reference-start -->
## Kit reference for Stepper

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/stepper_story.rs`.

Page title — **Stepper**

Page description — “A step-by-step process for users to navigate through a series of steps.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Horizontal Stepper | — |
| Icon Stepper | — |
| Vertical Stepper | — |
| Text Center | — |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Calendar](../../../design/kit-icons/calendar.svg) · [Inbox](../../../design/kit-icons/inbox.svg) · [Frame](../../../design/kit-icons/frame.svg) · [Info](../../../design/kit-icons/info.svg) · [Building2](../../../design/kit-icons/building-2.svg) · [Asterisk](../../../design/kit-icons/asterisk.svg) · [Folder](../../../design/kit-icons/folder.svg) · [CircleCheck](../../../design/kit-icons/circle-check.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/calendar.svg" width="24" height="24" alt="Calendar"> | Calendar | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/inbox.svg" width="24" height="24" alt="Inbox"> | Inbox | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/frame.svg" width="24" height="24" alt="Frame"> | Frame | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/info.svg" width="24" height="24" alt="Info"> | Info | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/building-2.svg" width="24" height="24" alt="Building2"> | Building2 | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/asterisk.svg" width="24" height="24" alt="Asterisk"> | Asterisk | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/folder.svg" width="24" height="24" alt="Folder"> | Folder | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/circle-check.svg" width="24" height="24" alt="CircleCheck"> | CircleCheck | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/72-stepper.jpg](../../../design/explorer-review/reference/light/72-stepper.jpg) | 1141 × 1399 | 220, 304, 373, 457, 526, 839, 908, 1015 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 72-stepper](../../../design/explorer-review/reference/light/72-stepper.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Stepper | 272 | 61 | 86 | 22 |
| A step-by-step process for users to navigate through a series of steps. | 272 | 100 | 510 | 15 |
| Horizontal Stepper | 272 | 192 | 135 | 15 |
| Step 1 | 459 | 272 | 38 | 13 |
| Step 2 | 677 | 272 | 40 | 13 |
| Step 3 | 896 | 272 | 41 | 13 |
| Icon Stepper | 272 | 345 | 91 | 15 |
| Order Details | 459 | 424 | 84 | 11 |
| Shipping | 606 | 424 | 55 | 14 |
| Finish | 901 | 424 | 36 | 11 |
| Preview | 754 | 425 | 49 | 10 |
| Vertical Stepper | 272 | 498 | 115 | 15 |
| Description for step 1. | 644 | 572 | 135 | 13 |
| Description for step 2. | 643 | 650 | 138 | 13 |
| Description for step 3. | 643 | 728 | 139 | 13 |
| Description for step 4. | 643 | 806 | 139 | 13 |
| Text Center | 272 | 880 | 82 | 12 |
| Step 1 | 519 | 960 | 38 | 13 |
| Step 2 | 678 | 960 | 40 | 13 |
| Step 3 | 837 | 960 | 41 | 13 |
| Desc for step 1. | 488 | 982 | 98 | 14 |
| Desc for step 2. | 647 | 982 | 100 | 14 |
| Desc for step 3. | 807 | 982 | 100 | 14 |

</details>

### Keep the order icons paired with their steps

The 480-pixel Icon Stepper starts at Order Details. Calendar, Inbox, Frame and Info represent Order Details, Shipping, Preview and Finish respectively.

[See the scenarios for Order icons stay paired with their step labels](#scenario-reference-1).

### Open Stepper from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/72-stepper.jpg)

The desktop sidebar places **Stepper** at position 72, counting Introduction as the first page.
Searching for `stepper` leaves only **Stepper**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

Size: Medium and Options precede four separate lists. Their step counts are 3, 4, 4 and 3 in order.


### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Vertical Stepper, fourth step | Step 4 |


### Vertical step labels

| Step | Symbol | Description |
| --- | --- | --- |
| Step 1 | Building2 | Description for step 1. |
| Step 2 | Asterisk | Description for step 2. |
| Step 3 | Folder | Description for step 3. |
| Step 4 | CircleCheck | Description for step 4. |

Selecting a vertical step changes the vertical example. Keep the horizontal selection independent.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Stepper in the component gallery

  Rule: The horizontal example starts on Step 2 of three and the icon example starts on Order Details

    Scenario: Open Stepper
      Given I have the component gallery open
      When I open Stepper
      Then the horizontal example starts on Step 2 of three and the icon example starts on Order Details
      And the sections in order are Horizontal Stepper, Icon Stepper, Vertical Stepper and Text Center
      And the groups contain exactly 3, 4, 4 and 3 items at Medium
      And the vertical example has four descriptions and the centered example has three

  Rule: Step 3 becomes current and the icon example still shows Order Details

    Scenario: Choose Step 3
      Given the horizontal example shows Step 2
      When I choose Step 3
      Then Step 3 becomes current and the icon example still shows Order Details

  Rule: Shipping becomes current between Order Details and Preview

    Scenario: Choose Shipping
      Given Order Details is current
      When I choose Shipping
      Then Shipping becomes current between Order Details and Preview
      And Finish stays last

  Rule: Its matching fourth description remains beside the active marker

    Scenario: Choose Step 4
      Given the vertical example is visible
      When I choose Step 4
      Then its matching fourth description remains beside the active marker

  Rule: The current steps remain visible and no step accepts a new choice

    Scenario: Enable Disabled
      Given the examples are enabled
      When I check Disabled in Options
      Then the current steps remain visible and no step accepts a new choice

  Rule: Order Details stays current and the other three selections stay unchanged

    Scenario: Try to select Finish
      Given Disabled is on
      When I try to select Finish
      Then Order Details stays current and the other three selections stay unchanged

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | A step-by-step process for users to navigate through a series of steps. |

  Rule: The active steps are 2, 1, 3 and 1

    Scenario: Compare their initial positions in order
      Given the four examples are visible
      When I compare their initial positions in order
      Then the active steps are 2, 1, 3 and 1
      And completed and current circles share the dark fill and keep their numbers or icons
      And the icons in order are Calendar, Inbox, Frame and Info
      And the vertical icons in order are Building2, Asterisk, Folder and CircleCheck

  Rule: Each step shows its own text

    Scenario: Compare the step descriptions
      Given Vertical Stepper and Text Center are visible
      When I read the descriptions in step order
      Then each step shows its own text
        | Step | Vertical Stepper | Text Center |
        | 1 | Description for step 1. | Desc for step 1. |
        | 2 | Description for step 2. | Desc for step 2. |
        | 3 | Description for step 3. | Desc for step 3. |
        | 4 | Description for step 4. | |
      And Text Center places each caption and description below its numbered circle

  Rule: Text Center marks Step 3 and the other three selections remain Step 2, Order Details and Step 3

    Scenario: Advance Text Center independently
      Given all four steppers have their initial selections
      When I select Step 3 in Text Center
      Then Text Center marks Step 3 and the other three selections remain Step 2, Order Details and Step 3
```

<!-- gallery-cases-end -->

```gherkin
Feature: Stepper gallery example

  Rule: The active marker moves to step three and prior steps show their completion state

    Scenario: Select Step 3
      Given the interactive example shows step two as current
      When I select Step 3
      Then the active marker moves to step three and prior steps show their completion state
```

<a id="scenario-reference-1"></a>

### Kit reference – Order icons stay paired with their step labels

```gherkin
Rule: Order icons stay paired with their step labels
Scenario: Keep the order icons paired with their steps
  Given the stepper is enabled
  When I choose Preview
  Then the active step carries the Frame icon
  And Shipping still uses Inbox and Finish still uses Info
```

## Verbs (actions)

I select Step 3.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I select Step 3, the active marker moves to step three and prior steps show their completion state.

## Invariants

Selecting a step preserves the sequence of step labels.

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Horizontal Stepper and Text Center | Numbered circles mark the steps. Horizontal Stepper starts at Step 2. Text Center starts at Step 1. |
| Icon Stepper | Calendar marks Order Details, Inbox marks Shipping, Frame marks Preview and Info marks Finish. Order Details starts on a dark circle. |
| Vertical Stepper | Building2, Asterisk, Folder and CircleCheck precede Steps 1 through 4. The first three circles start dark. The last starts pale. Options marks Disabled with Check when active. |

### Light · Horizontal Stepper, Icon Stepper, Vertical Stepper, Text Center

[![Light · Horizontal Stepper, Icon Stepper, Vertical Stepper, Text Center](../../../design/explorer-review/reference/light/72-stepper.jpg)](../../../design/explorer-review/reference/light/72-stepper.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Horizontal Stepper.** Start on Step 2. Select Step 3 and check the current marker. [stepper_story.rs:89](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L89-L104)
- **Icon Stepper.** Select Shipping and check the Inbox marker. Select Preview and check Frame. [stepper_story.rs:107](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L107-L125)
- **Vertical Stepper.** Confirm the step order runs vertically and the active marker follows a choice. [stepper_story.rs:128](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L128-L156)
- **Text Center.** Confirm each label aligns to the center of its marker when the sample has wide spacing. [stepper_story.rs:159](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/stepper_story.rs#L159-L189)
- **Panel settings.** The toolbar sets four sizes and one shared disabled state. [Explorer coverage](../../../checks/explorer-coverage/03-forms.md#stepper)

## Visual acceptance

Use the [measured Kit frames and source dimensions](../checks/04-acceptance/visuals.md).
Run all ten gallery cases in Local and signed in-process Server modes.
Start each case with fresh choices 2, 1, 3 and 1. Keep the other groups unchanged after each selection.
