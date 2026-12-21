# Separator — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [SeparatorStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L127). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/separator_story.rs#L42).

## Verbs (actions)

Open Separator and compare the three examples in reading order.

## Scope

Use both local and in-process server delivery.

## Laws

Only labeled rules interrupt their strokes. The values in the compact row are plain text.

## Invariants

Keep the section order, labels and patterns in both modes.

<!-- kit-reference-start -->
## Kit reference for Separator

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/separator_story.rs`.

Page title — **Separator**

Page description — “A separator that can be either vertical or horizontal.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Horizontal | Separates stacked content, with optional labels and dashed rules. |
| Vertical | Separates actions or values arranged in a row. |
| In Context | Horizontal and vertical rules can structure compact content. |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/61-separator.jpg](../../../design/explorer-review/reference/light/61-separator.jpg) | 1141 × 1399 | 203, 354, 454, 587, 687, 832 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 61-separator](../../../design/explorer-review/reference/light/61-separator.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Separator | 272 | 61 | 106 | 22 |
| A separator that can be either vertical or horizontal. | 268 | 96 | 374 | 24 |
| Horizontal | 272 | 156 | 72 | 12 |
| Separates stacked content, with optional labels and dashed rules. | 272 | 179 | 366 | 11 |
| With Label | 668 | 261 | 58 | 9 |
| Dashed With Label | 645 | 320 | 104 | 9 |
| Vertical | 272 | 407 | 53 | 12 |
| Separates actions or values arranged in a row. | 272 | 430 | 256 | 11 |
| Solid | 647 | 516 | 26 | 9 |
| Dashed | 724 | 516 | 41 | 9 |
| In Context | 272 | 640 | 73 | 12 |
| Hello GPUI Component | 325 | 710 | 166 | 16 |
| GitHub | 395 | 796 | 49 | 13 |
| Docs | 325 | 797 | 36 | 12 |
| Source | 478 | 797 | 50 | 12 |

</details>

### Keep rules aligned with their content

Horizontal examples separate stacked content. With Label and Dashed With Label interrupt the line with text. Vertical examples sit between adjacent items.

[See the scenarios for Separators stay aligned with their content](#scenario-reference-1).

### Open Separator from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/61-separator.jpg)

The desktop sidebar places **Separator** at position 61, counting Introduction as the first page.
Searching for `separator` leaves only **Separator**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

Keep the visible sentence and punctuation exactly as shown.

> GPUI Component is a Rust GUI components for building fantastic cross-platform desktop application by using GPUI.


### Place each rule relative to its neighbors

Kit `separator.rs` centers a one-pixel stroke half a pixel inside the rule.
The dashed pattern repeats every six pixels. Each cycle paints four pixels and leaves two clear.
The 520-pixel Horizontal group starts with 16 pixels above the first rule and uses 16-pixel gaps.

[See the scenarios for Compact links preserve their separator spacing](#scenario-reference-2).

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Separator in the component gallery
  Rule: Each delivery mode shows the same static examples in English
    Scenario: Open Separator
      Given Components is open locally or through the in-process server
      And the search field contains "separator"
      And the filtered list shows Separator with its detail closed
      When I open the Separator result
      Then the detail title reads Separator
      And I see exactly Horizontal, Vertical and In Context in that order
      And the examples have no icons, buttons or result messages

    Scenario: Read the vertical row
      Given the Separator detail is open
      When I inspect Vertical from left to right
      Then four rules share a height of 100 logical pixels
      And Solid and Dashed read horizontally at the centers of the second and fourth rules

    Scenario: Read the compact example
      Given the Separator detail is open
      When I read In Context
      Then Hello GPUI Component and its sentence precede a solid horizontal rule
      And two dashed vertical rules divide Docs, GitHub and Source in that order
      And none of these values takes focus or opens a link
      And the compact rules use the same pale border color in the light theme

    Scenario: Compare the visible headings and descriptions
      Given the Separator detail is open
      When I read each heading and the line below it
      Then I see these pairs in order
        | Heading | Description |
        | Separator | A separator that can be either vertical or horizontal. |
        | Horizontal | Separates stacked content, with optional labels and dashed rules. |
        | Vertical | Separates actions or values arranged in a row. |
        | In Context | Horizontal and vertical rules can structure compact content. |

    Scenario: Read the four rules in each example
      Given the Separator detail is open
      When I compare Horizontal from top to bottom and Vertical from left to right
      Then each group shows a plain solid, labeled solid, plain dashed and labeled dashed rule
      And the horizontal rules span 520 logical pixels
      And With Label and Dashed With Label interrupt only the second and fourth horizontal rules
      And each dash spans four logical pixels before a gap of two
      And solid lines and dashes appear pale gray against the white surface in the light theme

    Scenario: Read the supporting sentence
      Given the Separator detail is open
      When I read the smaller muted line under Hello GPUI Component
      Then I see this complete sentence
        | Description |
        | GPUI Component is a Rust GUI components for building fantastic cross-platform desktop application by using GPUI. |
```

<!-- gallery-cases-end -->

```gherkin
  Rule: Each delivery mode shows the same static examples in English
    Scenario: Open Separator
      Given Components is open locally or through the in-process server
      And the search field contains "separator"
      And the filtered list shows Separator with its detail closed
      When I open the Separator result
      Then the detail title reads Separator
      And I see exactly Horizontal, Vertical and In Context in that order
      And the examples have no icons, buttons or result messages

    Scenario: Read the vertical row
      Given the Separator detail is open
      When I inspect Vertical from left to right
      Then four rules share a height of 100 logical pixels
      And Solid and Dashed read horizontally at the centers of the second and fourth rules

    Scenario: Read the compact example
      Given the Separator detail is open
      When I read In Context
      Then Hello GPUI Component and its sentence precede a solid horizontal rule
      And two dashed vertical rules divide Docs, GitHub and Source in that order
      And none of these values takes focus or opens a link
      And the compact rules use the same pale border color in the light theme

    Scenario: Compare the visible headings and descriptions
      Given the Separator detail is open
      When I read each heading and the line below it
      Then I see these pairs in order
        | Heading | Description |
        | Separator | A separator that can be either vertical or horizontal. |
        | Horizontal | Separates stacked content, with optional labels and dashed rules. |
        | Vertical | Separates actions or values arranged in a row. |
        | In Context | Horizontal and vertical rules can structure compact content. |

    Scenario: Read the four rules in each example
      Given the Separator detail is open
      When I compare Horizontal from top to bottom and Vertical from left to right
      Then each group shows a plain solid, labeled solid, plain dashed and labeled dashed rule
      And the horizontal rules span 520 logical pixels
      And With Label and Dashed With Label interrupt only the second and fourth horizontal rules
      And each dash spans four logical pixels before a gap of two
      And solid lines and dashes appear pale gray against the white surface in the light theme

    Scenario: Read the supporting sentence
      Given the Separator detail is open
      When I read the smaller muted line under Hello GPUI Component
      Then I see this complete sentence
        | Description |
        | GPUI Component is a Rust GUI components for building fantastic cross-platform desktop application by using GPUI. |
```

<a id="scenario-reference-1"></a>

### Kit reference – Separators stay aligned with their content

```gherkin
Rule: Separators stay aligned with their content
Scenario: Keep rules aligned with their content
  Given I view Dashed With Label
  When I follow the line across the label
  Then the dashes stop before the lettering and resume beyond it
  And both parts share the same height on the page
```

<a id="scenario-reference-2"></a>

### Kit reference – Compact links preserve their separator spacing

```gherkin
Rule: Compact links preserve their separator spacing
Scenario: Inspect spacing around the compact links
  Given In Context shows Hello GPUI Component
  When I read down through the supporting text and links
  Then eight pixels separate the heading and supporting sentence
  And one solid horizontal rule has 16 pixels of space above and below it
  And Docs, GitHub and Source sit on one line
  And a vertical dashed rule has 16 pixels of space on each side between each pair
```

## Gallery acceptance checks

[Six cases](#scenarios) · [Visual measurements](../checks/04-acceptance/visuals.md)

## Kit sections and images

| Section | Compare |
| --- | --- |
| [Horizontal](../checks/04-acceptance/visuals.md#horizontal) | Four stacked lines and two centered labels |
| [Vertical](../checks/04-acceptance/visuals.md#vertical) | Four upright lines and two horizontal labels |
| [In Context](../checks/04-acceptance/visuals.md#in-context) | One sentence, one horizontal line and three values with two dashed dividers |

### Light · Horizontal, Vertical, In Context

[![Light · Horizontal, Vertical, In Context](../../../design/explorer-review/reference/light/61-separator.jpg)](../../../design/explorer-review/reference/light/61-separator.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
