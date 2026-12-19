# DescriptionList · Gallery story

<!-- kit-reference-start -->
## Kit reference for DescriptionList

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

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

### Open DescriptionList from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/22-descriptionlist.jpg)

The desktop sidebar places **DescriptionList** at position 22, counting Introduction as the first page.
The filter `list` returns DescriptionList, List, VirtualList in that order. Initially it opens DescriptionList.

```gherkin
Rule: The exact DescriptionList title opens the description list examples
Scenario: Choose DescriptionList among matching titles
  Given the sidebar search contains "list"
  When I choose the row named "DescriptionList"
  Then the highlighted row, heading and status name all read "DescriptionList"
  And the sidebar search still contains "list"
  And the body shows the DescriptionList example
```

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

<!-- kit-reference-end -->

## Context

The Kit registers [DescriptionListStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L88) for DescriptionList. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: DescriptionList Gallery story

  Rule: The user can compare layout options

    Scenario: Compare layout options
      Given the description list shows a Markdown value and a separator
      When I enable Vertical and clear Bordered
      Then each label sits above its value and the blank separator follows Author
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

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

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
Run every [gallery scenario](../checks/04-acceptance/gallery.feature) in Local and signed Server modes.
The eight labels use plain text. The values use Markdown. The separator has no text.
The toolbar controls size, orientation and borders. It never changes the three-column grouping.
