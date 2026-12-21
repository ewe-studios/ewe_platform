# Toggle gallery example

## Context

The Kit gallery registers [ToggleStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L147) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- kit-reference-start -->
## Kit reference for Toggle

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/toggle_story.rs`.

Page title — **Toggle**

Page description — “Turn an option on or off, alone or in a group.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Text and icon toggles with clear selected states. |
| Variants | Ghost and outline treatments for different surfaces. |
| Group | Connected toggles keep related choices together. |
| Single selection | One item at a time. Selecting the chosen item again clears it. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Star](../../../design/kit-icons/star.svg) · [Bell](../../../design/kit-icons/bell.svg) · [Inbox](../../../design/kit-icons/inbox.svg) · [Check](../../../design/kit-icons/check.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/star.svg" width="24" height="24" alt="Star"> | Star | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/bell.svg" width="24" height="24" alt="Bell"> | Bell | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/inbox.svg" width="24" height="24" alt="Inbox"> | Inbox | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/check.svg" width="24" height="24" alt="Check"> | Check | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/80-toggle.jpg](../../../design/explorer-review/reference/light/80-toggle.jpg) | 1141 × 1399 | 239, 304, 392, 567, 655, 720, 808, 917 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 80-toggle](../../../design/explorer-review/reference/light/80-toggle.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Toggle | 271 | 61 | 72 | 23 |
| Turn an option on or off, alone or in a group. | 272 | 100 | 315 | 15 |
| Default | 272 | 192 | 51 | 12 |
| Variants | 272 | 345 | 57 | 12 |
| Ghost and outline treatments for different surfaces. | 272 | 368 | 286 | 9 |
| Ghost | 679 | 416 | 37 | 10 |
| Outline | 675 | 494 | 45 | 11 |
| Group | 272 | 608 | 43 | 15 |
| Connected toggles keep related choices together. | 272 | 631 | 278 | 11 |
| Single selection | 272 | 760 | 113 | 16 |
| One item at a time. Selecting the chosen item again clears it. | 272 | 784 | 338 | 11 |
| Compact | 575 | 880 | 57 | 13 |

</details>

### Move the single period selection

Preview starts on and the star starts off. Bell, Inbox and Check repeat in Ghost and Outline. Bold, Italic and Code start clear.

[See the scenarios for Choosing a different period replaces the previous selection](#scenario-reference-1).

### Open Toggle from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/80-toggle.jpg)

The desktop sidebar places **Toggle** at position 80, counting Introduction as the first page.
Searching for `toggle` leaves only **Toggle**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

At Medium, Preview starts on. Its adjacent symbol and both three-symbol groups start off.
Bold, Italic and Code start off. Week alone starts on between Day and Month.
Compact, Comfortable and Spacious all start off.


### Clear one choice and combine formatting

[See the scenarios for Period selection and formatting use independent toggle rules](#scenario-reference-2).

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Toggle in the component gallery

  Rule: One Size menu reads "Size: Medium" above Default

    Scenario: Open Toggle
      Given I have the component gallery open
      When I open Toggle
      Then one Size menu reads "Size: Medium" above Default
      And Preview starts selected and the Star icon starts clear
      And Ghost and Outline each show only Bell, Inbox and Check in that order
      And Bold, Italic and Code form a connected text group without a summary
      And Week alone is selected in the joined Day, Week and Month row
      And Compact, Comfortable and Spacious form a separate clear row

  Rule: Preview clears and Favorite stays unchanged

    Scenario: Activate Preview
      Given Preview is selected
      When I activate Preview
      Then Preview clears and Favorite stays unchanged

  Rule: Favorite becomes selected without changing Preview

    Scenario: Activate the favorite icon
      Given Favorite is clear
      When I activate the favorite icon
      Then Favorite becomes selected without changing Preview

  Rule: Bold and Italic are selected together and Code stays clear

    Scenario: Choose Italic
      Given Bold is selected
      When I choose Italic
      Then Bold and Italic are selected together and Code stays clear

  Rule: Italic remains selected

    Scenario: Clear Bold
      Given Bold and Italic are selected
      When I clear Bold
      Then Italic remains selected

  Rule: Only Month is selected in the period group

    Scenario: Choose Month
      Given Week is selected
      When I choose Month
      Then only Month is selected in the period group

  Rule: The period group has no selected item

    Scenario: Choose Week again
      Given Week is selected
      When I choose Week again
      Then the period group has no selected item

  Rule: Only Comfortable is selected and the period group retains its selection

    Scenario: Choose Comfortable
      Given the density group is clear
      When I choose Comfortable
      Then only Comfortable is selected and the period group retains its selection

  Rule: Spacious replaces Comfortable without changing the formatting group

    Scenario: Choose Spacious
      Given Comfortable is selected
      When I choose Spacious
      Then Spacious replaces Comfortable without changing the formatting group

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Turn an option on or off, alone or in a group. |
        | Default | Text and icon toggles with clear selected states. |
        | Variants | Ghost and outline treatments for different surfaces. |
        | Group | Connected toggles keep related choices together. |
        | Single selection | One item at a time. Selecting the chosen item again clears it. |

  Rule: Ghost and Outline each show Bell, Inbox and Check with all six clear

    Scenario: Check the remaining toggle states
      Given the examples have just opened
      When I check the remaining toggle states
      Then Ghost and Outline each show Bell, Inbox and Check with all six clear
      And Bold, Italic and Code also start clear

  Rule: Only Bold is pressed without changing the selected Week or Preview

    Scenario: Select Bold
      Given the formatting group is clear
      When I select Bold
      Then only Bold is pressed without changing the selected Week or Preview

  Rule: All three remain pressed while the period selection stays unchanged

    Scenario: Select Code
      Given Bold and Italic are pressed
      When I select Code
      Then all three remain pressed while the period selection stays unchanged

  Rule: Bold and Italic stay pressed

    Scenario: Clear Code
      Given all three formatting controls are pressed
      When I clear Code
      Then Bold and Italic stay pressed

  Rule: Only the Ghost bell gains a pressed state and Outline stays clear

    Scenario: Press Bell in Ghost
      Given Ghost and Outline are clear
      When I press Bell in Ghost
      Then only the Ghost bell gains a pressed state and Outline stays clear
      And Ghost Bell has the Preview fill without a border

  Rule: Outline Inbox and Ghost Bell are both pressed

    Scenario: Press Inbox in Outline
      Given Ghost Bell is pressed
      When I press Inbox in Outline
      Then Outline Inbox and Ghost Bell are both pressed
      And both have the Preview fill and only Outline Inbox has an outline among those two

  Rule: Only Compact is selected in the density group and Week stays selected

    Scenario: Select the first density
      Given Week is selected and the density choices read Compact, Comfortable and Spacious with none selected
      When I choose Compact
      Then only Compact is selected in the density group and Week stays selected

  Rule: No density is selected and Week stays selected

    Scenario: Clear the first density
      Given Compact and Week are selected
      When I choose Compact again
      Then no density is selected and Week stays selected
      And Star and both Bell, Inbox and Check rows retain their icons, borders and pressed states
```

<!-- gallery-cases-end -->

```gherkin
Feature: Toggle gallery example

  Rule: Preview becomes unpressed while Star keeps its state

    Scenario: Clear Preview
      Given the gallery is showing Preview pressed
      When I clear Preview
      Then Preview becomes unpressed while Star keeps its state
```

<a id="scenario-reference-1"></a>

### Kit reference – Choosing a different period replaces the previous selection

```gherkin
Rule: Choosing a different period replaces the previous selection
Scenario: Move the single period selection
  Given Week is selected between Day and Month
  When I choose Month
  Then Month alone is selected in the period group
  And Preview stays on and the star stays off
```

<a id="scenario-reference-2"></a>

### Kit reference – Period selection and formatting use independent toggle rules

```gherkin
Rule: Period selection and formatting use independent toggle rules
Scenario: Clear the current week
  Given Preview and Week are on
  When I click Week
  Then Day, Week and Month are all off
  And Preview remains on

Scenario: Retain two formatting choices
  Given Preview and Bold are on
  And the calendar group has no selection
  When I click Code
  Then Bold and Code are on together
  And Italic stays off
  And Preview remains on
  And the calendar group stays clear
```

## Verbs (actions)

I clear Preview.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I clear Preview, Preview becomes unpressed while Star keeps its state.

## Invariants

Preview and detail read the same Preview value.

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default | The selected Preview text sits before an unselected Star. Activating Star changes its pressed state independently of Preview. |
| Variants | Ghost and Outline each show Bell, Inbox and Check in that order. The six controls start clear. Press one and verify that only its selected treatment changes. |
| Group and Single selection | Bold, Italic and Code are text toggles. Week starts selected. The density choices start clear. |

### Light · Default, Variants, Group, Single selection

[![Light · Default, Variants, Group, Single selection](../../../design/explorer-review/reference/light/80-toggle.jpg)](../../../design/explorer-review/reference/light/80-toggle.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes where supported.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Default.** starts with Preview pressed and Favorite off. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L71-L100)
- **Variants.** keep six independent values. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L103-L167)
- **Group.** joins Bold, Italic and Code. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L170-L187)
- **Single selection.** allows one or no choice in each group. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toggle_story.rs#L190-L239)
- **Size.** starts at Medium. Compare XSmall, Small, Medium and Large without changing Preview. [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L580-L610)

## Layout and state checks

Follow the [section measurements](../checks/04-acceptance/visuals.md) and all [18 cases](#scenarios).
One Size menu controls all 17 choices. It starts at Medium.
The four sections contain 2, 6, 3 and 6 choices respectively.
Only Preview and Week start pressed. Changing size preserves all values.
Gallery navigation and reset belong to Explorer. Keep those checks separate from the Kit image comparison.
