# Feature: Tag — Story

<!-- kit-reference-start -->
## Kit reference for Tag

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/tag_story.rs`.

Page title — **Tag**

Page description — “A short item that can be used to categorize or label content.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | — |
| Outline | — |
| Rounded | — |
| Square | — |
| Colors | — |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/76-tag.jpg](../../../design/explorer-review/reference/light/76-tag.jpg) | 1141 × 1399 | 220, 278, 347, 405, 474, 532, 601, 659, 728, 819 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 76-tag](../../../design/explorer-review/reference/light/76-tag.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Tag | 271 | 62 | 38 | 22 |
| A short item that can be used to categorize or label content. | 272 | 99 | 432 | 16 |
| Default | 272 | 191 | 51 | 13 |
| Outline | 272 | 319 | 50 | 12 |
| Secondary | 517 | 372 | 59 | 11 |
| Rounded | 272 | 446 | 63 | 12 |
| Square | 272 | 573 | 50 | 15 |
| Colors | 272 | 700 | 45 | 12 |

</details>

### Keep shape separate from meaning

Each of the first four rows starts with Tag, Secondary, Danger, Success, Warning and Info. Default and Outline add Custom at the end.
The Colors section limits its content width to 640 pixels.

```gherkin
Rule: Tag shape does not change its meaning
Scenario: Keep shape separate from meaning
  Given I locate the Danger label
  When I compare Rounded and Square
  Then both keep the danger treatment
  And only the rounded example has pill ends
```

### Open Tag from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/76-tag.jpg)

The desktop sidebar places **Tag** at position 76, counting Introduction as the first page.
Searching for `tag` leaves only **Tag**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

The page starts at Size: Medium. The gallery exposes this size menu separately from the tag drawings.


### Compare text sizes, corners and fills

Kit `tag.rs` uses a one-pixel border with a line height of 1.25 times the text size.
Use eight pixels between neighboring tags. The following values assume a 16-pixel root text size.

| Choice | Text size | Horizontal padding per side | Vertical padding per side | Default corner radius |
| --- | ---: | ---: | ---: | --- |
| XSmall and Small | 10 | 6 | 2 | Half the theme radius |
| Medium | 12 | 10 | 4 | Theme radius |
| Large | 14 | 10 | 4 | Theme radius |

```gherkin
Rule: Custom tags keep their separate styles
Scenario: Compare the two custom tags
  Given the Default and Outline rows both end in Custom
  When I compare their lettering and edges
  Then Default has indigo 50 text on an indigo 500 fill with an indigo 500 edge
  And Outline has indigo 500 text and edge around a transparent interior
  And Rounded and Square each end at Info after six tags
  And the Colors group omits Gray
```

Rounded keeps fully curved ends and Square keeps zero corner radius at every size.

<!-- kit-reference-end -->

## Context

This example tracks the status meaning and label. Kit registers `TagStory` for this panel. Count 44 tags across Default, Outline, Rounded, Square and Colors. Check that the color list excludes Gray.

## Scenarios

```gherkin
Feature: Recognize a status across tag styles

  Rule: The shared size reaches every tag group

    Scenario: B4 — I change the shared size from Medium to Large
      Given the shared size is Medium
      When I change the shared size from Medium to Large
      Then the labels grow across all five groups

    Scenario: B5 — I compare Rounded and Square
      Given the Tag panel is open
      When I compare Rounded and Square
      Then the square tags have no rounded corners
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I change the shared size from Medium to Large | the labels grow across all five groups |
| B5 | I compare Rounded and Square | the square tags have no rounded corners |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. The shared size reaches every tag group.

## Invariants

I1. A style change preserves the status meaning.
I2. Repeating an observation leaves the status meaning and label unchanged.

## Kit sections and images

[Tag measurements and visual checks](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default and Outline | Tag, Secondary, Danger, Success, Warning, Info and Custom use text. Custom uses indigo. The two rows distinguish filled and outlined treatments. |
| Rounded, Square and Colors | The shape rows end at Info. Colors displays 18 tinted tags with colored borders. None of these tags uses a leading symbol. |

### Light · Default, Outline, Rounded, Square, Colors

[![Light · Default, Outline, Rounded, Square, Colors](../../../design/explorer-review/reference/light/76-tag.jpg)](../../../design/explorer-review/reference/light/76-tag.jpg)

<!-- end Kit sections -->

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

### Named acceptance checks

[Explorer sections](../../../checks/explorer-coverage/06-visuals.md#tag) · [Reference images](../research/01-source.md#reference-images)

Record the actual observation and capture for each row in Local and signed Server modes.
Compare preview and detail. Report any missing example separately.
The observations below define expectations. They do not report product results.

| Named check | Expected observation | Source |
| --- | --- | --- |
| 01 Default | Read seven labels from Tag to Custom. Danger precedes Success. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs#L59-L73) |
| 02 Outline | Compare the seven outlined labels with Default. Their order stays the same. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs#L76-L106) |
| 03 Rounded | Inspect six rounded labels. Their ends are fully rounded. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs#L109-L148) |
| 04 Square | Compare six square labels with Rounded. All corners are square. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs#L151-L190) |
| 05 Colors | Count 18 colored tags. Gray is absent. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/tag_story.rs#L193-L206) |
| 06 Panel settings | Apply each toolbar size from XSmall through Large. All groups share one size. XSmall and Small have equal dimensions. | [Reference](../../../checks/explorer-coverage/06-visuals.md#tag) |

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
