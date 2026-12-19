# GroupBox — Story

## Context

The gallery registers [GroupBoxStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L98). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L67).

Use the [five Kit sections](../checks/04-acceptance/check.md) in their source order.

## Verbs (actions)

Open the example. Change settings. Read the groups and use both buttons.

## Scope

A selection changes only its own setting.

## Laws

A selection changes only its own setting.

## Invariants

The two profile switches have the same label and independent values.

<!-- kit-reference-start -->
## Kit reference for GroupBox

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/group_box_story.rs`.

Page title — **GroupBox**

Page description — “A styled container element that with an optional title         to groups related content together.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | — |
| Filled | — |
| Outlined | — |
| Without Title | — |
| Custom Style | — |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/32-groupbox.jpg](../../../design/explorer-review/reference/light/32-groupbox.jpg) | 1141 × 1399 | 184, 384, 465, 709, 790, 964, 1045, 1138, 1219 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 32-groupbox](../../../design/explorer-review/reference/light/32-groupbox.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| GroupBox | 272 | 61 | 107 | 22 |
| A styled container element that with an optional title to groups related content together. | 272 | 100 | 629 | 15 |
| Default | 272 | 156 | 51 | 12 |
| Email notifications | 443 | 205 | 130 | 12 |
| Filled | 272 | 437 | 36 | 12 |
| Contributions &amp; activity | 443 | 486 | 168 | 15 |
| Make profile private and hide activity | 459 | 536 | 265 | 16 |
| Include private contributions on my profile | 459 | 578 | 303 | 16 |
| Private contributions never reveal repository names. | 443 | 677 | 330 | 12 |
| Outlined | 272 | 762 | 59 | 12 |
| Appearance | 443 | 811 | 86 | 15 |
| Without Title | 272 | 1017 | 91 | 12 |
| Make profile private and hide activity | 460 | 1085 | 265 | 16 |
| Custom Style | 272 | 1191 | 95 | 15 |
| This is a custom style | 475 | 1258 | 161 | 15 |
| container. | 481 | 1356 | 69 | 13 |

</details>

### Change only the appearance choice

Keep All activity, Product updates and Account activity inside Email notifications. Place Save preferences below those options.

[See the scenarios for Appearance changes stay within their own group](#scenario-reference-1).

### Open GroupBox from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/32-groupbox.jpg)

The desktop sidebar places **GroupBox** at position 32, counting Introduction as the first page.
The filter `group` returns GroupBox, Input Group in that order. Initially it opens GroupBox.

[See the scenarios for The exact GroupBox title opens the group box examples](#scenario-reference-2).

### Live Kit observation on Mac

All activity, Product updates and Account activity start clear above Save preferences. In the next group the first switch starts on and the second starts off.

### Change a single setting in each box

Kit `group_box_story.rs` starts all three notification boxes clear. The Filled switches start on and off respectively.
Without Title starts on. Appearance starts at System. The two Save buttons have no persistence action in this example.

[See the scenarios for Group boxes keep separate choices for activity and privacy](#scenario-reference-3).

Custom Style uses a semibold title with a single text-height line and 12 pixels of horizontal padding.
The rounded content has a two-pixel border and 16 pixels of horizontal and 12 pixels of vertical padding.
Display title_style and GroupBox as inline code in the explanation.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: GroupBox in the component gallery

  Rule: Default shows Email notifications with All activity, Product updates, Account activity and Save preferences

    Scenario: Open GroupBox
      Given I have the component gallery open
      When I open GroupBox
      Then Default shows Email notifications with All activity, Product updates, Account activity and Save preferences
      And Filled shows Contributions & activity and explains private contributions
      And Outlined shows Appearance with Light, Dark and System
      And Without Title shows one outlined privacy row before Custom Style
      And the five sections have no heading icons or extra actions

  Rule: Only Product updates is checked and System remains selected

    Scenario: Change Product updates
      Given the first group is visible
      When I change Product updates
      Then only Product updates is checked and System remains selected

  Rule: All three switches are on and the footer stays unchanged

    Scenario: Change Include private contributions on my profile
      Given the filled group is visible
      When I change Include private contributions on my profile
      Then all three switches are on and the footer stays unchanged

  Rule: Only Dark is selected within Appearance

    Scenario: Choose Dark
      Given Appearance shows System
      When I choose Dark
      Then only Dark is selected within Appearance

  Rule: Without Title has no group title or title gap

    Scenario: Read Custom Style
      Given the final groups are visible
      When I read Custom Style
      Then Without Title has no group title or title gap
      And Custom Style shows “This is a custom style” above a rounded two-pixel outline
      And the first sentence reads “You can use title_style to customize the style of the title.”
      And the next sentence reads “And any style in GroupBox will apply to the content container.”

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | A styled container element that with an optional title to groups related content together. |

  Rule: All three email options start clear and System is selected under Appearance

    Scenario: Inspect the initial settings
      Given Default is visible
      When I inspect the initial settings
      Then all three email options start clear and System is selected under Appearance
      And the Filled and Without Title privacy switches start on and private contributions starts off

  Rule: The Filled switch stays on while the untitled switch turns off

    Scenario: Turn off the switch in Without Title
      Given both privacy switches are on
      When I turn off the switch in Without Title
      Then the Filled switch stays on while the untitled switch turns off

  Rule: Light alone is selected without changing the gallery theme

    Scenario: Choose Light
      Given System is selected
      When I choose Light
      Then Light alone is selected without changing the gallery theme

  Rule: Only System is selected and email settings stay unchanged

    Scenario: Select System using the keyboard
      Given Dark is selected
      When I select System using the keyboard
      Then only System is selected and email settings stay unchanged

  Rule: The group keeps Product updates checked without opening a dialog or reporting success

    Scenario: Choose Save preferences
      Given Product updates is checked
      When I choose Save preferences
      Then the group keeps Product updates checked without opening a dialog or reporting success

  Rule: Both first switches have the label “Make profile private and hide activity”

    Scenario: Compare privacy labels
      Given Filled and Without Title are visible
      When I compare the privacy controls
      Then both first switches have the label “Make profile private and hide activity”
      And only Filled includes “Include private contributions on my profile”
      And the hint below Filled reads “Private contributions never reveal repository names.”
```

<!-- gallery-cases-end -->

```gherkin
Rule: A selection changes only its own setting

  Scenario: Open GroupBox
    Given I have the component gallery open
    When I open GroupBox
    Then Default shows Email notifications with All activity, Product updates, Account activity and Save preferences
    And Filled shows Contributions & activity and explains private contributions
    And Outlined shows Appearance with Light, Dark and System
    And Without Title shows one outlined privacy row before Custom Style
    And the five sections have no heading icons or extra actions

  Scenario: Change Product updates
    Given the first group is visible
    When I change Product updates
    Then only Product updates is checked and System remains selected

  Scenario: Change Include private contributions on my profile
    Given the filled group is visible
    When I change Include private contributions on my profile
    Then all three switches are on and the footer stays unchanged

  Scenario: Choose Dark
    Given Appearance shows System
    When I choose Dark
    Then only Dark is selected within Appearance

  Scenario: Read Custom Style
    Given the final groups are visible
    When I read Custom Style
    Then Without Title has no group title or title gap
    And Custom Style shows “This is a custom style” above a rounded two-pixel outline
    And the first sentence reads “You can use title_style to customize the style of the title.”
    And the next sentence reads “And any style in GroupBox will apply to the content container.”

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A styled container element that with an optional title to groups related content together. |

  Scenario: Inspect the initial settings
    Given Default is visible
    When I inspect the initial settings
    Then all three email options start clear and System is selected under Appearance
    And the Filled and Without Title privacy switches start on and private contributions starts off

  Scenario: Turn off the switch in Without Title
    Given both privacy switches are on
    When I turn off the switch in Without Title
    Then the Filled switch stays on while the untitled switch turns off

  Scenario: Choose Light
    Given System is selected
    When I choose Light
    Then Light alone is selected without changing the gallery theme

  Scenario: Select System using the keyboard
    Given Dark is selected
    When I select System using the keyboard
    Then only System is selected and email settings stay unchanged

  Scenario: Choose Save preferences
    Given Product updates is checked
    When I choose Save preferences
    Then the group keeps Product updates checked without opening a dialog or reporting success

  Scenario: Compare privacy labels
    Given Filled and Without Title are visible
    When I compare the privacy controls
    Then both first switches have the label “Make profile private and hide activity”
    And only Filled includes “Include private contributions on my profile”
    And the hint below Filled reads “Private contributions never reveal repository names.”
```

<a id="scenario-reference-1"></a>

### Kit reference – Appearance changes stay within their own group

```gherkin
Rule: Appearance changes stay within their own group
Scenario: Change only the appearance choice
  Given I select Light in the outlined group
  When I choose Dark
  Then Dark alone is selected among Light, Dark and System
  And the notification choices stay unchanged
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact GroupBox title opens the group box examples

```gherkin
Rule: The exact GroupBox title opens the group box examples
Scenario: Choose GroupBox among matching titles
  Given the sidebar search contains "group"
  When I choose the row named "GroupBox"
  Then the highlighted row, heading and status name all read "GroupBox"
  And the sidebar search still contains "group"
  And the body shows the GroupBox example
```

<a id="scenario-reference-3"></a>

### Kit reference – Group boxes keep separate choices for activity and privacy

```gherkin
Rule: Group boxes keep separate choices for activity and privacy
Scenario: Select only All activity
  Given no notifications are selected
  When I check All activity
  Then Product updates and Account activity remain unchecked
  And Save preferences stays below the three choices

Scenario: Distinguish two identically worded privacy switches
  Given both switches named Make profile private and hide activity are on
  When I turn off the switch in Without Title
  Then the same wording in Filled still has its switch on
  And Include private contributions on my profile remains off
  And System remains selected in Appearance
```

## Gallery acceptance checks

- **Default**. Toggle Product updates and check its two neighbor values. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L74-L105)
- **Filled**. Read the Contributions & activity footer and toggle a switch independently of the other switch. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L108-L141)
- **Outlined**. Choose Dark within Appearance and check that only Dark is selected. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L144-L160)
- **Without Title**. Toggle the profile switch and check that the group has no title space. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L163-L177)
- **Custom Style**. Compare the larger corners and the title and content border styles. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/group_box_story.rs#L180-L205)

## Kit sections and images

[Section measurements and negative checks](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Group controls | Only System starts checked. Light and Dark have empty circles. The story supplies no standalone heading icon. |

### Light · Default, Filled, Outlined, Without Title, Custom Style

[![Light · Default, Filled, Outlined, Without Title, Custom Style](../../../design/explorer-review/reference/light/32-groupbox.jpg)](../../../design/explorer-review/reference/light/32-groupbox.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
