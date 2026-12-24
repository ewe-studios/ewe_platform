# Feature: Avatar — Story

## Context

This example tracks the portrait and fallback. Kit registers `AvatarStory` for this panel. Compare named and unnamed portraits. Check removal in the base example. The gallery shows the two states together. Check the user and building symbols.

<!-- kit-reference-start -->
## Kit reference for Avatar

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/avatar_story.rs`.

Page title — **Avatar**

Page description — “Represent a person or organization with an image or fallback.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Image | Use an image when one is available. |
| Fallback | Show initials or an icon when no image is available. |
| Group | Groups can limit visible avatars and show overflow. |
| Custom shape | Set an explicit size and corner radius. |
| Custom style | Add borders and shadows to the image. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Building2](../../../design/kit-icons/building-2.svg) · [User](../../../design/kit-icons/user.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/building-2.svg" width="24" height="24" alt="Building2"> | Building2 | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/user.svg" width="24" height="24" alt="User"> | User | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/06-avatar.jpg](../../../design/explorer-review/reference/light/06-avatar.jpg) | 1141 × 1399 | 239, 320, 408, 489, 577, 726, 814, 947, 1035, 1168 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 06-avatar](../../../design/explorer-review/reference/light/06-avatar.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Avatar | 271 | 62 | 70 | 17 |
| Represent a person or organization with an image or fallback. | 272 | 100 | 440 | 15 |
| Image | 272 | 192 | 43 | 15 |
| Use an image when one is available. | 272 | 215 | 198 | 11 |
| Fallback | 272 | 361 | 58 | 12 |
| Show initials or an icon when no image is available. | 272 | 384 | 282 | 11 |
| Group | 272 | 530 | 43 | 15 |
| Groups can limit visible avatars and show overflow. | 272 | 553 | 283 | 11 |
| Custom shape | 272 | 767 | 103 | 15 |
| Set an explicit size and corner radius. | 272 | 790 | 206 | 11 |
| Custom style | 272 | 988 | 93 | 15 |
| Add borders and shadows to the image. | 272 | 1011 | 219 | 11 |

</details>

### Preserve both portrait groups at every size

Use the Kit portraits in order. Their account numbers are 5518, 28998859, 20092316, 22312482, 150917089 and 20337280.
Kit supplies six portraits to the upper row. Its default limit shows only the first three without an overflow marker.
The lower row shows the first five of eleven plus a separate ⋯ circle.
At Medium, the upper centers sit near x=664, 698 and 732 at y=618.
The lower centers sit near x=604, 638, 672, 705 and 739 at y=686. The pale mint ellipsis centers near x=792.
See `component/src/avatar/avatar_group.rs` for the default limit and paint order.
Leave four pixels before that circle. Leave 20 pixels between rows. Earlier portraits cover later portraits at each overlap.

| Size | Diameter in pixels | Center spacing in pixels |
| --- | --- | --- |
| Extra small | 16 | 11.2 |
| Small | 24 | 16.8 |
| Medium (initial) | 48 | 33.6 |
| Large | 80 | 56 |

The two custom portraits keep their 100-pixel boxes. The first has a 20-pixel corner radius. The second has a three-pixel border and small shadow.

[See the scenarios for Portrait groups retain their membership at every avatar size](#scenario-reference-1).

### Open Avatar from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/06-avatar.jpg)

The desktop sidebar places **Avatar** at position 6, counting Introduction as the first page.
Searching for `avatar` leaves only **Avatar**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

Size: Medium is the only button inside the page. Portraits and the overflow circle do not add extra buttons.

### Portrait order and fallback details

The Image row uses the first and second accounts. Fallback shows the initials for Jason Lee, the person outline and the building outline.
The name supplies initials even when the first image fails to load. An unnamed failed image uses its placeholder.
The named fallback without an image uses its own tinted outline. Images and anonymous placeholders keep neutral borders.
Custom shape uses the first portrait. Custom style uses the third portrait.

The upper row takes accounts 1 through 6. The lower row takes all 11.
Read the account numbers in this order from Kit `avatar_story.rs`.

| Position | Account | Upper row | Lower row |
| --- | --- | --- | --- |
| 1 | 5518 | Visible | Visible |
| 2 | 28998859 | Visible | Visible |
| 3 | 20092316 | Visible | Visible |
| 4 | 22312482 | Hidden | Visible |
| 5 | 150917089 | Hidden | Visible |
| 6 | 20337280 | Hidden | Hidden |
| 7 | 629429 | Outside group | Hidden |
| 8 | 583231 | Outside group | Hidden |
| 9 | 1264109 | Outside group | Hidden |
| 10 | 2936367 | Outside group | Hidden |
| 11 | 1253486 | Outside group | Hidden |

Each new portrait covers 70 percent of its diameter beyond the preceding one.
The following widths include the lower marker and its four-pixel gap. Measure before rounding to whole pixels.

| Size | Overlap in pixels | Upper width in pixels | Lower width in pixels |
| --- | ---: | ---: | ---: |
| Extra small | 4.8 | 38.4 | 80.8 |
| Small | 7.2 | 57.6 | 119.2 |
| Medium | 14.4 | 115.2 | 234.4 |
| Large | 24 | 192 | 388 |

Center each group independently. The first portrait stays on top at the overlap and moves to the right in a right-to-left layout.
The marker stays at the trailing edge. It never replaces the fifth visible portrait.


### Group spacing in a 953 × 1038 light window

Gray placeholders reserve the portrait positions while the pictures load.
The size menu lists XSmall, Small, Medium and Large. A check marks Medium initially.
The two Medium portraits center at x 572 and 636 on y 280.
The JL initials, person outline and building outline center at x 540, 604 and 668 on y 449.

| Size | Row | Center height | Face centers from left | Three-dot marker center |
| --- | --- | ---: | --- | --- |
| Medium | Upper | 618 | 570, 604, 638 | None |
| Medium | Lower | 686 | 510, 544, 578, 612, 646 | 698 |
| Large | Upper | 698 | 548, 604, 660 | None |
| Large | Lower | 798 | 450, 506, 562, 618, 674 | 758 |

Both rows start with a photograph, a black drawing on white and a painted face.
The lower row adds yellow spiral eyes and a person with glasses before the pale mint marker.
Changing Medium to Large increases the distance between face centers from 34 to 56 pixels.
The fixed 100-pixel examples retain their size.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Avatar in the component gallery

  Rule: Image shows circular portraits 5518 and 28998859 in order with a 16 pixel gap

    Scenario: Open Avatar
      Given I have the component gallery open
      When I open Avatar
      Then Image shows circular portraits 5518 and 28998859 in order with a 16 pixel gap
      And Fallback shows JL for Jason Lee, User and Building2 in order with 16 pixel gaps
      And Group shows overlapping portraits and a separate limited group

  Rule: I see 5518, 28998859, 20092316, 22312482 and 150917089 in order and the final circle shows an ellipsis

    Scenario: Read the limited group
      Given the group has eleven portraits with a limit of five
      When I read the limited group
      Then I see 5518, 28998859, 20092316, 22312482 and 150917089 in order and the final circle shows an ellipsis

  Rule: Image, fallback and grouped portraits shrink from 48 to 24 pixels

    Scenario: Choose a smaller size
      Given the adjustable portraits use Medium
      When I choose Small
      Then image, fallback and grouped portraits shrink from 48 to 24 pixels
      And the fixed custom shape keeps its rounded square and the styled portrait retains its border and shadow

  Rule: The first Image portrait inside Custom shape occupies a 100 pixel square with a 20 pixel corner radius

    Scenario: Inspect Custom shape
      Given the size menu is set to Large
      When I inspect Custom shape
      Then the first Image portrait inside Custom shape occupies a 100 pixel square with a 20 pixel corner radius

  Rule: Custom style keeps the third portrait 100 pixels across with a three-pixel border and a small shadow

    Scenario: Inspect Custom style
      Given the size menu is set to XSmall
      When I inspect Custom style
      Then Custom style keeps the third portrait 100 pixels across with a three-pixel border and a small shadow

  Rule: Set the sample size to the selected size. The toolbar shows the selected size and only that size is checked

    Scenario Outline: Set the sample size to <size>
      Given Size offers XSmall, Small, Medium and Large in order with Medium initially checked
      When I choose <size>
      Then the toolbar reads Size: <size> and only that size is checked
      And Image, Fallback and Group measure <pixels> pixels across and both custom portraits retain their fixed dimensions

      Examples:
        | size | pixels |
        | XSmall | 16 |
        | Small | 24 |
        | Medium | 48 |
        | Large | 80 |

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Avatar | Represent a person or organization with an image or fallback. |
        | Image | Use an image when one is available. |
        | Fallback | Show initials or an icon when no image is available. |
        | Group | Groups can limit visible avatars and show overflow. |
        | Custom shape | Set an explicit size and corner radius. |
        | Custom style | Add borders and shadows to the image. |

  Rule: The first portrait overlaps the next portrait at the same edge in both groups

    Scenario: Compare the overlap at the starting edge
      Given both groups are visible
      When I compare the overlap at the starting edge
      Then the first portrait overlaps the next portrait at the same edge in both groups

  Rule: The upper row has just the first three of six portraits and no overflow symbol

    Scenario: Compare the complete Group block at Medium
      Given Avatar shows the original Kit portraits at Medium
      When I read both centered rows in Group
      Then the upper row has just the first three of six portraits and no overflow symbol
      And the lower row repeats them before the yellow portrait, the blue portrait and a separate circle containing ⋯
      And the portraits overlap their neighbors by three tenths of their diameter
      And each earlier portrait covers the leading edge of the following portrait
      And the ellipsis circle has a four pixel gap after the fifth portrait
      And the two rows have a 20 pixel gap
      And no initials row, numeric overflow or Toggle overflow button appears inside Group

  Rule: The first settled view shows the two Image portraits and both custom portraits

    Scenario: Inspect the first settled Avatar view
      Given I start a fresh gallery at Medium with the light theme
      When I open Avatar without changing the theme or resizing the window
      Then the first settled view shows the two Image portraits and both custom portraits
      And all three upper and five lower Group positions show the original pictures
      And no portrait position shows a blank circle, a loading fill or replacement text

  Rule: Only Custom style has a soft shadow below the continuous three-pixel border

    Scenario: Compare the shadows on the two custom portraits
      Given both custom portraits appear at Medium in the light theme
      When I compare their lower edges
      Then only Custom style has a soft shadow below the continuous three-pixel border
      And the shadow fades to the white background without a hard second edge
```

<!-- gallery-cases-end -->

```gherkin
Feature: Recognize a person without a portrait

  Rule: The fallback depends on the supplied identity

    Scenario: B4 — I compare the three fallback examples
      Given the Avatar panel has a Fallback section
      When I compare the three fallback examples
      Then I see JL, a user symbol and a building symbol

    Scenario: B5 — I compare Image with Fallback
      Given Image and Fallback are visible together
      When I compare Image with Fallback
      Then Jason Lee has a portrait in Image and JL in Fallback

    Scenario: B6 — I compare both groups
      Given Medium is active
      When I compare the two centered rows in Group
      Then the upper row shows three portraits without an overflow symbol
      And the lower row repeats those portraits before two more portraits and a separate ellipsis
      And each earlier portrait covers three tenths of the next portrait
```

<a id="scenario-reference-1"></a>

### Kit reference – Portrait groups retain their membership at every avatar size

```gherkin
Rule: Portrait groups retain their membership at every avatar size
Scenario: Preserve both portrait groups at every size
  Given the two groups use Medium
  When I choose Large
  Then each portrait overlaps its neighbor by 24 pixels
  And the upper row shows three portraits and no marker
  And the lower row shows five portraits followed by an ellipsis without a numeric count
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I compare the three fallback examples | I see JL, a user symbol and a building symbol |
| B5 | I compare Image with Fallback | Jason Lee has a portrait in Image and JL in Fallback |
| B6 | I compare both groups | The upper row shows three portraits. The lower row shows five and a separate ellipsis. |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. The fallback depends on the supplied identity.

## Invariants

I1. An available portrait takes priority over initials.
I2. Repeating an observation leaves the portrait and fallback unchanged.

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Fallback | Keep initials distinct from the centered User fallback and custom Building2 placeholder. Fit each symbol inside its avatar. |

### Light · Image, Fallback, Group, Custom shape, Custom style

[![Light · Image, Fallback, Group, Custom shape, Custom style](../../../design/explorer-review/reference/light/06-avatar.jpg)](../../../design/explorer-review/reference/light/06-avatar.jpg)

<!-- end Kit sections -->

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

### Named acceptance checks

[Explorer sections](../../../checks/explorer-coverage/06-visuals.md#avatar) · [Reference images](../research/01-source.md#reference-images)

Record the actual observation and capture for each row in Local and signed Server modes.
Compare preview and detail. Report any missing example separately.
The observations below define expectations. They do not report product results.

| Named check | Expected observation | Source |
| --- | --- | --- |
| 01 Image | Compare the two circular portraits in their original order. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L80-L89) |
| 02 Fallback | Compare the three missing portraits. The row shows JL, a user symbol and a building symbol. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L92-L101) |
| 03 Group | Read the first six portraits with the default limit. Only the first three appear. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L104-L121) |
| 04 Limited group | Read the eleven portraits with a limit of five. Five portraits precede the ellipsis. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L115-L121) |
| 05 Custom shape | Measure the portrait. Its width is 100 pixels and its corner radius is 20 pixels. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L124-L131) |
| 06 Custom style | Inspect the 100-pixel portrait. A three-pixel border and shadow surround it. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/avatar_story.rs#L134-L143) |
| 07 Toolbar | Change the shared size. Standard portraits measure 16, 24, 48 and 80 pixels while custom sizes stay fixed. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/lib.rs#L580-L610) |

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

## Gallery comparison

Use the [section measurements](../checks/04-acceptance/visuals.md) and [nine scenarios](#scenarios).
Size starts at Medium. Only one choice has a check mark.
Image, Fallback and Group change together. Both custom portraits retain their dimensions and source images.
Keep the preview actions outside the detail page.

## Initial portrait display

[Check all twelve picture positions and the shadow](../checks/04-acceptance/visuals.md#first-settled-frame).
Open the page once in a fresh process. No additional action should be necessary for the pictures to appear.
Keep the [delivery mode evidence](../checks/04-acceptance/check.md#first-view-evidence) separate from file and geometry checks.

## Desktop observations on Mac

The [comparison](../checks/04-acceptance/desktop/results.md) includes the first load, both delivery modes and both themes.
Compare the [original Kit image](../../../design/explorer-review/reference/light/06-avatar.jpg) with the upper and lower examples.

![Image, Fallback and Group](../checks/04-acceptance/desktop/local/Light-Medium-Top.png)

![Custom shape and Custom style](../checks/04-acceptance/desktop/local/Light-Medium-Bottom.png)

![Selected Large size in the dark theme](../checks/04-acceptance/desktop/server/Dark-Large-Menu.png)
