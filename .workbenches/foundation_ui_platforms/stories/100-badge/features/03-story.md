# Feature: Badge — Story

<!-- kit-reference-start -->
## Kit reference for Badge

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/badge_story.rs`.

Page title — **Badge**

Page description — “A red dot that indicates the number of unread messages.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Icon | — |
| Count | — |
| Badge icon | — |
| Dot | — |
| Color | — |
| Nested | — |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Bell](../../../design/kit-icons/bell.svg) · [Inbox](../../../design/kit-icons/inbox.svg) · [Check](../../../design/kit-icons/check.svg) · [Star](../../../design/kit-icons/star.svg) · [Asterisk](../../../design/kit-icons/asterisk.svg) · [Sun](../../../design/kit-icons/sun.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/bell.svg" width="24" height="24" alt="Bell"> | Bell | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/inbox.svg" width="24" height="24" alt="Inbox"> | Inbox | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/check.svg" width="24" height="24" alt="Check"> | Check | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/star.svg" width="24" height="24" alt="Star"> | Star | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/asterisk.svg" width="24" height="24" alt="Asterisk"> | Asterisk | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/sun.svg" width="24" height="24" alt="Sun"> | Sun | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/07-badge.jpg](../../../design/explorer-review/reference/light/07-badge.jpg) | 1141 × 1399 | 220, 269, 338, 419, 488, 569, 638, 719, 788, 869, 938, 1051 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 07-badge](../../../design/explorer-review/reference/light/07-badge.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Badge | 272 | 61 | 68 | 22 |
| Icon | 272 | 192 | 29 | 12 |
| Count | 272 | 310 | 42 | 12 |
| Badge icon | 272 | 450 | 79 | 32 |
| Dot | 272 | 610 | 25 | 12 |
| Color | 272 | 760 | 38 | 12 |
| Nested | 272 | 910 | 50 | 12 |

</details>

### Cap counts without changing dot markers

Use 99 as the numeric limit. Quantities above that limit show 99+. Keep the marker attached to its host when the size changes.

```gherkin
Rule: Count limits apply to numbers while dot markers keep their form
Scenario: Cap counts without changing dot markers
  Given the Count examples represent 3 and 103
  When I change the size
  Then the counts still read 3 and 99+
  And the dot examples contain no digits
```

### Open Badge from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/07-badge.jpg)

The desktop sidebar places **Badge** at position 7, counting Introduction as the first page.
Searching for `badge` leaves only **Badge**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

The size control starts at Medium. The displayed counts and dots expose no separate actions.

### Position both marks on each portrait

Kit `badge.rs` places counts at the upper end and icon circles at the lower end.
In English the end is the right edge. A dot measures six pixels across and touches the upper corner.
Icon circles have a one-pixel rim in the background color. Counts use ten-pixel white text with two pixels of padding.
The minimum count width is 14 pixels. A three-character cap reads 99+.

| Size | Icon circle diameter | Count top relative to portrait | Overhang per displayed character |
| --- | ---: | ---: | ---: |
| XSmall or Small | 10 | −4 | 4 |
| Medium | 16 | −3 | 3 |
| Large | 24 | 2 | 1 |

All measurements use logical pixels. A negative top starts above the portrait.
Read Nested left to right. The first two count badges always use Large. The lower marks follow the toolbar size.

| Portrait source number | Upper right | Lower right | Portrait size |
| --- | --- | --- | --- |
| 5518 | Red 99+ from 212 | Cyan Check | Toolbar |
| 20092316 | Green 2 | Yellow Star | Large |
| 22312482 | Green 3 | Green Asterisk | Toolbar |
| 150917089 | Red dot | Red Sun | Small |

```gherkin
Rule: Badge sizing applies to nested marks
Scenario: Reduce the nested marks
  Given Nested appears at Medium
  When I choose Small
  Then the lower circles change from 16 to 10 pixels across
  And the first two counts retain their Large offsets
  And the third count extends four pixels past the portrait
  And the fourth dot stays six pixels across without a numeral
```

<!-- kit-reference-end -->

## Context

This example tracks the unread count and display limit. Kit registers `BadgeStory` for this panel. Compare icons and portraits with counts 3 and 103. Inspect the nested check, star, asterisk and sun.

## Scenarios

```gherkin
Feature: Read the unread count

  Rule: A dot carries no numeric label

    Scenario: B4 — I open the Dot example
      Given the Badge panel shows unread messages
      When I open the Dot example
      Then the dot contains no number

    Scenario: B5 — I compare the Color examples
      Given the Badge panel is open
      When I compare the Color examples
      Then I see a blue count of 3 and a green dot
```

```gherkin
Rule: Each marker stays attached to the correct picture

  Scenario: Compare the six groups
    Given the Badge example opens at Medium
    When I inspect the gallery
    Then I see Icon, Count, Badge icon, Dot, Color and Nested in order
    And each example uses the portraits and corner markers in the visual comparison

  Scenario: Change to Large
    Given the Size menu shows Medium
    When I choose Large
    Then the adjustable portraits measure 80 logical pixels
    And the second and fourth Nested portraits remain at 80 and 24 logical pixels
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I open the Dot example | the dot contains no number |
| B5 | I compare the Color examples | I see a blue count of 3 and a green dot |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. A dot carries no numeric label.

## Invariants

I1. The display limit never changes the unread count.
I2. Repeating an observation leaves the unread count and display limit unchanged.

## Kit sections and images

[Measured visual checks for all six groups](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Icon and Badge icon | Bell and Inbox scale with the size choice. The small overlay uses Check on cyan or Star on yellow. |
| Nested | Keep cyan Check, yellow Star, green Asterisk and red Sun in their assigned corner overlays. Count and dot badges stay separate. |

### Light · Icon, Count, Badge icon, Dot, Color, Nested

[![Light · Icon, Count, Badge icon, Dot, Color, Nested](../../../design/explorer-review/reference/light/07-badge.jpg)](../../../design/explorer-review/reference/light/07-badge.jpg)

<!-- end Kit sections -->

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

### Named acceptance checks

[Explorer sections](../../../checks/explorer-coverage/06-visuals.md#badge) · [Reference images](../research/01-source.md#reference-images)

Record the actual observation and capture for each row in Local and signed Server modes.
Compare preview and detail. Report any missing example separately.
The observations below define expectations. They do not report product results.

| Named check | Expected observation | Source |
| --- | --- | --- |
| 01 Icon | Compare the bell and inbox. Counts of 3 and 103 display as 3 and 99+. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L64-L77) |
| 02 Count | Read the two portrait badges. Their displays also show 3 and 99+. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L80-L95) |
| 03 Badge icon | Compare the portraits. One carries a cyan check and the other a yellow star. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L98-L121) |
| 04 Dot | The dot appears without a number. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L124-L130) |
| 05 Color | Compare the colored badges. The blue count reads 3 and the green dot has no number. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L133-L157) |
| 06 Nested | Read the check, star, asterisk and sun in order. Their source values are 212, 2, 3 and a dot. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/badge_story.rs#L160-L218) |

Start at Medium. Check all four sizes. The gallery excludes application controls. Check the Inbox workflow in the application preview separately.

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
