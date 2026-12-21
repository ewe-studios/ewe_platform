# DescriptionList · Gallery story

## Context

The Kit registers [DescriptionListStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L88) for DescriptionList. The [source record](../research/01-source.md) lists the example and its visual references.

<!-- kit-reference-start -->
## Kit reference for DescriptionList

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/description_list_story.rs`.

Page title — **DescriptionList**

Page description — “Present labels and values in a structured summary.”

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/22-descriptionlist.jpg](../../../design/explorer-review/reference/light/22-descriptionlist.jpg) | 1141 × 1399 | No continuous line in the measured area |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 22-descriptionlist](../../../design/explorer-review/reference/light/22-descriptionlist.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| DescriptionList | 272 | 61 | 163 | 22 |
| Present labels and values in a structured summary. | 272 | 100 | 366 | 15 |
| Name | 348 | 228 | 36 | 10 |
| GPUI Component | 468 | 228 | 125 | 15 |
| Description | 348 | 262 | 72 | 13 |
| You can easily create your native desktop application by using GPUI | 467 | 364 | 488 | 16 |
| Component. | 468 | 391 | 87 | 15 |
| Author | 827 | 425 | 43 | 11 |
| Longbridge | 947 | 425 | 81 | 16 |
| Version | 347 | 426 | 47 | 10 |
| License | 588 | 426 | 48 | 10 |
| UI, Desktop, | 947 | 469 | 87 | 16 |
| Category | 828 | 470 | 58 | 13 |
| Repository | 348 | 483 | 68 | 13 |
| Framework | 947 | 495 | 80 | 13 |
| This is a long | 347 | 530 | 84 | 14 |
| label for | 348 | 553 | 51 | 11 |
| Platform | 348 | 576 | 53 | 11 |

</details>

### Keep labels paired when changing orientation

Options offers Vertical followed by Bordered. The border starts enabled. The long platform value lists macOS, Windows, Linux.

[See the scenarios for Label and value pairs survive layout changes](#scenario-reference-1).

### Open DescriptionList from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/22-descriptionlist.jpg)

The desktop sidebar places **DescriptionList** at position 22, counting Introduction as the first page.
The filter `list` returns DescriptionList, List, VirtualList in that order. Initially it opens DescriptionList.

[See the scenarios for The exact DescriptionList title opens the description list examples](#scenario-reference-2).

### Live Kit observation on Mac

The first controls read Size: Medium and Options. The summary starts with GPUI Component and a multiline description.

### Keep the summary rows together

Kit `description_list_story.rs` limits the summary to 720 pixels and three columns.
Options lists Vertical first and Bordered second. Only Bordered starts checked.

| Row | Content from left to right | Requested column spans |
| ---: | --- | --- |
| 1 | Name — GPUI Component | 1 |
| 2 | Description — three paragraphs | 3 |
| 3 | Version — 0.1.0, License — Apache-2.0, Author — Longbridge | 1, 1, 1 |
| 4 | Separator without label or value | 3 |
| 5 | Repository — https://github.com/longbridge/gpui-kit, Category — UI, Desktop, Framework | 2, 1 |
| 6 | This is a long label for Platform — macOS, Windows, Linux | 1 |

The description emphasizes Button, Input, Table, List, Select and DatePicker in that order.
The repository address is text in the example.

[See the scenarios for Stacked description lists can omit the borders](#scenario-reference-3).

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: DescriptionList in the component gallery

  Rule: Name shows GPUI Component, Version shows 0.1.0, License shows Apache-2.0 and Author shows Longbridge

    Scenario: Open DescriptionList
      Given I have the component gallery open
      When I open DescriptionList
      Then Name shows GPUI Component, Version shows 0.1.0, License shows Apache-2.0 and Author shows Longbridge
      And Repository shows https://github.com/longbridge/gpui-kit and Category shows UI, Desktop, Framework
      And each label has a right rule and only License, Author and Category have a left rule
      And This is a long label for Platform pairs with macOS, Windows, Linux

  Rule: Every label moves above its own value and the long platform label still belongs to the three platforms

    Scenario: Enable Vertical
      Given the description is horizontal
      When I enable Vertical
      Then every label moves above its own value and the long platform label still belongs to the three platforms
      And each label has only a bottom rule and the five row rules remain

  Rule: The outer frame and dividing lines separate complete entries without moving the repository address into the next entry

    Scenario: Enable Bordered
      Given the list has no border
      When I enable Bordered
      Then the outer frame and dividing lines separate complete entries without moving the repository address into the next entry

  Rule: The entries return to horizontal pairs with the borders retained

    Scenario: Disable Vertical
      Given the list is vertical and bordered
      When I disable Vertical
      Then the entries return to horizontal pairs with the borders retained

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Present labels and values in a structured summary. |

  Rule: Size reads Medium and Options shows Vertical clear above Bordered checked

    Scenario: Read Options for DescriptionList
      Given the example is untouched
      When I read Options for DescriptionList
      Then Size reads Medium and Options shows Vertical clear above Bordered checked

  Rule: The description spans three columns with the three exact paragraphs in visuals.md

    Scenario: Read the Description row
      Given the bordered horizontal layout is visible
      When I read the Description row
      Then the description spans three columns with the three exact paragraphs in visuals.md
      And the middle paragraph emphasizes Button, Input, Table, List, Select and DatePicker in order
      And the last says “You can easily create your native desktop application by using GPUI Component.”

  Rule: A blank eight-pixel band follows Version, License and Author

    Scenario: Inspect the divider
      Given the description list is horizontal
      When I inspect the divider
      Then a blank eight-pixel band follows Version, License and Author
      And Repository spans two columns with Category beside it

  Rule: The border disappears and every label stays with its original value

    Scenario: Disable Bordered
      Given the bordered horizontal layout is visible
      When I disable Bordered
      Then the border disappears and every label stays with its original value
      And no label fill, separator fill or internal rule remains

  Rule: The labels and values use the selected size and the divider stays below Version, License and Author

    Scenario Outline: Set Size to <size>
      Given the original example shows Medium
      And I select <start> in Size
      When I select <size> in Size
      Then the labels and values use <size> and the divider stays below Version, License and Author

      Examples:
        | start  | size   |
        | Medium | XSmall |
        | Medium | Small  |
        | Large  | Medium |
        | Medium | Large  |

  Rule: The desktop receives exactly one link request for https://github.com/longbridge/gpui-kit

    Scenario: Follow the repository link
      Given the horizontal summary shows Repository
      When I activate its address
      Then the desktop receives exactly one link request for https://github.com/longbridge/gpui-kit

  Rule: Compare the default light layout. The toolbar and all six rows match the measured positions in visuals.md

    Scenario: Compare the default light layout
      Given the light gallery measures 1141 by 1399 pixels
      When I open DescriptionList
      Then the toolbar and all six rows match the measured positions in visuals.md

  Rule: Vertical stays checked and every label stays above its value

    Scenario: Remove borders after stacking labels
      Given I enable Vertical
      When I clear Bordered
      Then Vertical stays checked and every label stays above its value
      And the blank separator stays between Author and Repository
```

<!-- gallery-cases-end -->

```gherkin
Feature: DescriptionList Gallery story

  Rule: The user can compare layout options

    Scenario: Compare layout options
      Given the description list shows a Markdown value and a separator
      When I enable Vertical and clear Bordered
      Then each label sits above its value and the blank separator follows Author
```

<a id="scenario-reference-1"></a>

### Kit reference – Label and value pairs survive layout changes

```gherkin
Rule: Label and value pairs survive layout changes
Scenario: Keep labels paired when changing orientation
  Given the summary has borders
  When I toggle Vertical
  Then Name stays paired with GPUI Component
  And Version stays paired with 0.1.0
  And License stays paired with Apache-2.0
  And the borders remain visible
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact DescriptionList title opens the description list examples

```gherkin
Rule: The exact DescriptionList title opens the description list examples
Scenario: Choose DescriptionList among matching titles
  Given the sidebar search contains "list"
  When I choose the row named "DescriptionList"
  Then the highlighted row, heading and status name all read "DescriptionList"
  And the sidebar search still contains "list"
  And the body shows the DescriptionList example
```

<a id="scenario-reference-3"></a>

### Kit reference – Stacked description lists can omit the borders

```gherkin
Rule: Stacked description lists can omit the borders
Scenario: Stack the labels and remove the borders
  Given Vertical and Bordered are both checked
  When I turn Bordered off
  Then each label remains above its own value
  And Version, License and Author still share one row
  And Repository precedes Category below that row
  And the long Platform label remains paired with macOS, Windows, Linux
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare layout options | Each label sits above its value and the blank separator follows Author. |

## Scope

Own the example setup and observation needed to compare layout options. The base and themed features own reusable behavior.

## Laws

L1. Changing appearance preserves the reading order.

## Invariants

I1. A separator remains distinct from term-value entries.

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Summary rows | The story supplies text values and a repository link. The rows have no leading symbols. |

### Light · Name, Description, Version, License, Author, Repository, Category, Platform

[![Light · Name, Description, Version, License, Author, Repository, Category, Platform](../../../design/explorer-review/reference/light/22-descriptionlist.jpg)](../../../design/explorer-review/reference/light/22-descriptionlist.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

Use the [section measurements and state checks](../checks/04-acceptance/visuals.md).
Run every [gallery scenario](#scenarios) in Local and signed Server modes.
The eight labels use plain text. The values use Markdown. The separator has no text.
The toolbar controls size, orientation and borders. It never changes the three-column grouping.
