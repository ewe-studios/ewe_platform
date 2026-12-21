# Feature: Badge — Story

## Context

This example tracks the unread count and display limit. Kit registers `BadgeStory` for this panel. Compare icons and portraits with counts 3 and 103. Inspect the nested check, star, asterisk and sun.

<!-- kit-reference-start -->
## Kit reference for Badge

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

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

[See the scenarios for Count limits apply to numbers while dot markers keep their form](#scenario-reference-1).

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

[See the scenarios for Badge sizing applies to nested marks](#scenario-reference-2).

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Badge in the component gallery

  Rule: Icon shows 3 on Bell and 99+ on Inbox for the count of 103

    Scenario: Open Badge
      Given I have the component gallery open
      When I open Badge
      Then Icon shows 3 on Bell and 99+ on Inbox for the count of 103
      And Count shows the same values over the first and second portraits
      And Count overlays two portraits while Icon overlays icons

  Rule: A cyan check and yellow star appear on separate portraits

    Scenario: Compare the two markers
      Given Badge icon is visible
      When I compare the two markers
      Then a cyan check and yellow star appear on separate portraits
      And Dot shows one small marker without a number

  Rule: The blue count shows 3 and the green dot has no numeral

    Scenario: Compare Color and Nested
      Given the Color section is visible
      When I compare Color and Nested
      Then the blue count shows 3 and the green dot has no numeral
      And the nested examples keep their distinct outer and inner markers without hiding the portraits

  Rule: The host icons and adjustable portraits grow and their badges stay attached to the same corners

    Scenario: Select a larger size
      Given the size menu shows Medium
      When I select a larger size
      Then the host icons and adjustable portraits grow and their badges stay attached to the same corners

  Rule: The single dot contains no numeral even though the count is one

    Scenario: Read the dot over the first portrait
      Given Dot is visible
      When I read the dot over the first portrait
      Then the single dot contains no numeral even though the count is one

  Rule: The combinations appear in this order

    Scenario: Compare the outer and inner badges from left to right
      Given all four nested portraits are visible
      When I compare the outer and inner badges from left to right
      Then the combinations appear in this order
        | Portrait | Outer | Inner |
        | 5518 | 99+ for 212 | Cyan check |
        | 20092316 | Green 2 | Yellow star |
        | 22312482 | Green 3 | Green asterisk |
        | 150917089 | Dot | Red sun |

  Rule: The cyan check overlays the first Count portrait and the yellow star overlays the third Avatar portrait

    Scenario: Compare Badge icon with Count
      Given the first two portrait examples are visible
      When I compare Badge icon with Count
      Then the cyan check overlays the first Count portrait and the yellow star overlays the third Avatar portrait

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | A red dot that indicates the number of unread messages. |

  Rule: Bell and Inbox use the selected size

    Scenario Outline: Set Size to <size>
      Given the original example shows Medium
      When I select <size> in Size
      Then Bell and Inbox use <size>
      And the first two outer badges in Nested stay Large
      And the second nested portrait stays Large and the last stays Small
      And the first and third nested portraits use <size>

      Examples:
        | size |
        | XSmall |
        | Small |
        | Medium |
        | Large |

  Rule: Icon, Count, Badge icon, Dot, Color and Nested each appear once in that order

    Scenario: Read the example groups from top to bottom
      Given Badge opens in the light theme at Medium
      When I inspect the full gallery page
      Then Icon, Count, Badge icon, Dot, Color and Nested each appear once in that order
      And each group centers its examples inside its own bordered box
      And only the Size trigger appears above the six groups
      And no Inbox command, Clear button, Document pin or Reset button appears

  Rule: Count shows portraits 5518 and 28998859 with red 3 and 99+ at the upper right

    Scenario: Inspect the markers on the actual pictures
      Given Badge opens in English at Medium
      When I compare the portraits and their markers
      Then Count shows portraits 5518 and 28998859 with red 3 and 99+ at the upper right
      And Badge icon shows portraits 5518 and 20092316 with cyan Check and yellow Star at the lower right
      And Dot and both Color examples show portrait 5518
      And the four Nested examples keep counts or dots above symbols on the right
      And every picture shows its original image instead of initials or an empty circle

  Rule: The menu offers XSmall, Small, Medium and Large in order

    Scenario: Open the Size menu
      Given Size reads Medium
      When I open Size
      Then the menu offers XSmall, Small, Medium and Large in order
      And only Medium has the selection mark
```

<!-- gallery-cases-end -->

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

<a id="scenario-reference-1"></a>

### Kit reference – Count limits apply to numbers while dot markers keep their form

```gherkin
Rule: Count limits apply to numbers while dot markers keep their form
Scenario: Cap counts without changing dot markers
  Given the Count examples represent 3 and 103
  When I change the size
  Then the counts still read 3 and 99+
  And the dot examples contain no digits
```

<a id="scenario-reference-2"></a>

### Kit reference – Badge sizing applies to nested marks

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

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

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

## Desktop observations on Mac

Compare the [Kit image](../../../design/explorer-review/reference/light/07-badge.jpg) with the [measured results](../checks/04-acceptance/desktop/results.md).

![Icon, Count, Badge icon, Dot and Color](../checks/04-acceptance/desktop/local/Light-Medium-Top.png)

![Lower sections and Nested](../checks/04-acceptance/desktop/local/Light-Medium-Bottom.png)

![Size menu at Medium](../checks/04-acceptance/desktop/local/Light-Medium-Menu.png)
