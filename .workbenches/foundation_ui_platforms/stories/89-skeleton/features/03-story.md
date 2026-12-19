# Skeleton — Gallery acceptance

## Context

Kit registers `SkeletonStory` for this example. See the [source record](../research/01-source.md).

Both examples stay in the loading state. Only separate Foundation fixtures receive profile data.

<!-- kit-reference-start -->
## Kit reference for Skeleton

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/skeleton_story.rs`.

Page title — **Skeleton**

Page description — “Use to show a placeholder while content is loading.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Text | Represents an avatar and text while profile content loads. |
| Card | Combines media and text placeholders in a content card. |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/67-skeleton.jpg](../../../design/explorer-review/reference/light/67-skeleton.jpg) | 1141 × 1399 | 203, 284, 384, 645 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 67-skeleton](../../../design/explorer-review/reference/light/67-skeleton.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Skeleton | 272 | 61 | 93 | 18 |
| Use to show a placeholder while content is loading. | 272 | 100 | 368 | 15 |
| Text | 272 | 156 | 29 | 12 |
| Represents an avatar and text while profile content loads. | 272 | 179 | 319 | 11 |
| Card | 272 | 337 | 33 | 12 |

</details>

### Pulse without resizing the placeholders

Both examples use a 360-pixel section. A 48-pixel circular placeholder sits beside two 16-pixel lines. The lower line spans two thirds of the text area.
The card reserves 180 pixels for media. Its lower text line spans 200 pixels.

[See the scenarios for Skeleton pulsing preserves placeholder dimensions](#scenario-reference-1).

### Open Skeleton from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/67-skeleton.jpg)

The desktop sidebar places **Skeleton** at position 67, counting Introduction as the first page.
Searching for `skeleton` leaves only **Skeleton**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

Text contains a 48-pixel circle centered at (542,244). Leave 12 pixels before the two bars at x=578.
The upper bar spans 300 pixels at y=224. The lower bar spans 200 pixels at y=248. Both are 16 pixels high.
Card contains a 200 by 180 pixel block at (598,401). Two 200 by 16 pixel bars start at y=589 and 613.
All three share the left edge at x=598. Keep an eight-pixel gap between adjacent blocks.


### Follow a complete placeholder pulse

Kit `skeleton.rs` uses the theme skeleton color at its original opacity in both gallery examples.
The two-second pulse multiplies that opacity by a factor from one to one half and back.
The change eases in and out. The table describes one uninterrupted cycle before the background blends with the page.

| Elapsed seconds | Pulse factor | Fraction of original theme opacity |
| ---: | ---: | ---: |
| 0 | 1 | 1 |
| 1 | 0.5 | 0.5 |
| 2 | 1 | 1 |

[See the scenarios for Skeleton opacity changes across the pulse](#scenario-reference-2).

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Skeleton in the component gallery

  Rule: Text shows a circular avatar placeholder next to text bars of different widths

    Scenario: Open Skeleton
      Given I have the component gallery open
      When I open Skeleton
      Then Text shows a circular avatar placeholder next to text bars of different widths
      And Card shows a larger media rectangle with text placeholders below
      And the centered Text row measures 360 pixels with a 48-pixel circle and a 12-pixel gap
      And both examples have exactly three shapes and no icons or controls
      And the first text bar fills its column and the next spans two thirds

  Rule: All six shapes keep their sizes and positions

    Scenario: Observe one animation cycle
      Given the examples are loading
      When I observe one animation cycle
      Then all six shapes keep their sizes and positions
      And each shape keeps its neutral #f5f5f5 fill over white padding
      And their opacity halves after one second and returns after two seconds

  Rule: The media and text bars stay within the card without covering Text

    Scenario: Read Card
      Given the window is narrow enough to constrain the Text row
      When I read Card
      Then the media and text bars stay within the card without covering Text

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Use to show a placeholder while content is loading. |
        | Text | Represents an avatar and text while profile content loads. |
        | Card | Combines media and text placeholders in a content card. |

  Rule: A centered 200-pixel stack starts with a full-width image block 180 pixels high

    Scenario: Compare its three shapes
      Given the Card section is visible
      When I compare its three shapes
      Then a centered 200-pixel stack starts with a full-width image block 180 pixels high
      And a full-width bar appears above a 200-pixel bar below the image
      And both bars measure 16 pixels high with 8-pixel gaps between shapes
      And clicking each shape leaves focus unchanged and sends no action
      And the card remains a loading example without changing into a profile
```

<!-- gallery-cases-end -->

```gherkin
Feature: Compare the loading shapes

  Rule: Both examples stay in the loading state. Only separate Foundation fixtures receive profile data

    Scenario: B3 — I compare the two stacked Text bars
      Given Text shows a round placeholder
      When I compare the two stacked Text bars
      Then The first bar fills its column and the second spans two thirds

    Scenario: B4 — I inspect the loading shapes
      Given Card is visible
      When I inspect the loading shapes
      Then A 200-by-180-pixel media block sits above two 200-pixel bars
```

<a id="scenario-reference-1"></a>

### Kit reference – Skeleton pulsing preserves placeholder dimensions

```gherkin
Rule: Skeleton pulsing preserves placeholder dimensions
Scenario: Pulse without resizing the placeholders
  Given the profile and card placeholders are visible
  When I observe a full two-second cycle
  Then opacity falls to half its starting level and returns smoothly
  And the circle, lines and card keep their bounds
```

<a id="scenario-reference-2"></a>

### Kit reference – Skeleton opacity changes across the pulse

```gherkin
Rule: Skeleton opacity changes across the pulse
Scenario: Compare the faint and strong phases
  Given Text and Card are visible together
  When the placeholders reach their faintest phase
  Then the Text circle keeps its 48-pixel diameter
  And both pairs of text bars retain eight pixels between lines
  And the Card media area keeps its height of 180 pixels
  And the next strong phase restores contrast at the same edges
```

## Scope

Use the [full gallery scenarios](#scenarios) for the remaining sections, values and interactions.

## Invariants

Both examples stay in the loading state. Only separate Foundation fixtures receive profile data.

## Kit sections and images

[Measured Text and Card layouts, source dimensions and manual checks](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Text and Card | Text has a pale circle and two bars. Card has a pale rectangular image area and two bars below. These are placeholders without action symbols. |

### Light · Text, Card

[![Light · Text, Card](../../../design/explorer-review/reference/light/67-skeleton.jpg)](../../../design/explorer-review/reference/light/67-skeleton.jpg)

<!-- end Kit sections -->

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)

## Named acceptance checks

Open each section in both delivery modes. Click each placeholder. Verify unchanged focus, zero actions and six loading shapes.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Text | A 48-pixel circle precedes 300-pixel and 200-pixel bars. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/skeleton_story.rs#L58-L77) |
| Card | The media and both lines share a 200-pixel width and leave focus unchanged. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/skeleton_story.rs#L80-L105) |
