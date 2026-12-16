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

### Keep labels paired when changing orientation

Options offers Vertical followed by Bordered. The border starts enabled. The long platform value lists macOS, Windows, Linux.

```gherkin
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
Scenario: Choose DescriptionList among matching titles
  Given the sidebar search contains "list"
  When I choose the row named "DescriptionList"
  Then the highlighted row, heading and status name all read "DescriptionList"
  And the sidebar search still contains "list"
  And the body shows the DescriptionList example
```

### Live Kit observation on Mac

The first controls read Size: Medium and Options. The summary starts with GPUI Component and a multiline description.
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
