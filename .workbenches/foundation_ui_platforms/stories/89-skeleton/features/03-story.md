# Skeleton — Gallery acceptance

<!-- kit-reference-start -->
## Kit reference for Skeleton

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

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

```gherkin
Rule: Skeleton pulsing preserves placeholder dimensions
Scenario: Pulse without resizing the placeholders
  Given the profile and card placeholders are visible
  When I observe a full two-second cycle
  Then opacity falls to half its starting level and returns smoothly
  And the circle, lines and card keep their bounds
```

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

<!-- kit-reference-end -->

## Context

Kit registers `SkeletonStory` for this example. See the [source record](../research/01-source.md).

Both examples stay in the loading state. Only separate Foundation fixtures receive profile data.

## Scenarios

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

## Scope

Use the [full gallery scenarios](../checks/04-acceptance/gallery.feature) for the remaining sections, values and interactions.

## Invariants

Both examples stay in the loading state. Only separate Foundation fixtures receive profile data.

## Kit sections and images

[Measured Text and Card layouts, source dimensions and manual checks](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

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
