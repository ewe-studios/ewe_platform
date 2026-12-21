# Image — Gallery acceptance

## Context

Kit registers `ImageStory` for this example. See the [source record](../research/01-source.md).

The gallery shows one image. Image navigation belongs to the separate application example.

<!-- kit-reference-start -->
## Kit reference for Image

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/image_story.rs`.

Page title — **Image**

Page description — “Image and SVG image supported.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Remote SVG | Loads and renders an SVG from a remote URL. |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/35-image.jpg](../../../design/explorer-review/reference/light/35-image.jpg) | 1141 × 1399 | 203, 416 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 35-image](../../../design/explorer-review/reference/light/35-image.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Image | 272 | 62 | 66 | 22 |
| Image and SVG image supported. | 272 | 100 | 241 | 15 |
| Remote SVG | 272 | 156 | 90 | 12 |
| Loads and renders an SVG from a remote URL. | 272 | 179 | 258 | 9 |

</details>

### Center the remote artwork

Use the Kit asset `https://pub.lbkrs.com/files/202503/vEnnmgUM6bo362ya/sdk.svg`. The reference section is 480 pixels wide.
The rounded inner panel spans the content width and has a one-pixel theme border.

[See the scenarios for Remote artwork stays centered in its available space](#scenario-reference-1).

### Open Image from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/35-image.jpg)

The desktop sidebar places **Image** at position 35, counting Introduction as the first page.
Searching for `image` leaves only **Image**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

The sidebar filter Image selects this page alone. The image has no separate activation control.

### Identify the entire drawing at the narrower width

In the 953 × 1038 light Mac window the outer section spans x 271–936 and y 203–416.
The inner rounded frame spans x 364–843 and y 220–399. The artwork centers near (604, 310).
The blue Python panel covers approximately x 542–611 and y 273–345.
The yellow Rust circle overlaps the panel edge and ends near x 670. Both interior symbols are white.

[See the scenarios for Image decorations identify each symbol separately](#scenario-reference-2).

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Image in the component gallery

  Background:
    Given I filter the English component gallery for image

  Rule: I read "Image" and "Image and SVG image supported."

    Scenario: Open Image
      When I click Image
      Then I read "Image" and "Image and SVG image supported."
      And the only image uses "https://pub.lbkrs.com/files/202503/vEnnmgUM6bo362ya/sdk.svg"
      And no search icon, fallback, chart or chart controls appear
      And the image label names Python and Rust once each in visual order

  Rule: Narrow the Image window. The same artwork stays centered in the 480 by 180 frame without a fallback

    Scenario: Narrow the Image window
      Given the Image window measures 1141 by 1399
      And the complete Python and Rust artwork sits centered in a 480 by 180 frame
      When I resize the window to 640 by 760
      Then the same artwork stays centered in the 480 by 180 frame without a fallback
      And all four edges stay inside the frame and the frame stays inside the viewport
      And the picture keeps its 397 to 242 proportions at 96 pixels high

  Rule: Widen the narrow Image window. The same artwork stays centered in the 480 by 180 frame without a fallback

    Scenario: Widen the narrow Image window
      Given the Image window measures 640 by 760
      And the complete Python and Rust artwork sits centered in a 480 by 180 frame
      When I resize the window to 1320 by 1000
      Then the same artwork stays centered in the 480 by 180 frame without a fallback
      And all four edges stay inside the frame and the frame stays inside the viewport
      And the picture keeps its 397 to 242 proportions at 96 pixels high

  Rule: Compare the visible headings and descriptions. Each heading precedes its description in the same left column

    Scenario: Compare the visible headings and descriptions
      Given I open Image with Enter
      When I read the page and its only section from top to bottom
      Then each heading precedes its description in the same left column
        | Heading    | Description                                |
        | Image      | Image and SVG image supported.             |
        | Remote SVG | Loads and renders an SVG from a remote URL. |
      And the example follows the section description without overlap

  Rule: A blue Python square sits left of a gold Rust circle with construction lines visible

    Scenario: Compare the complete artwork
      Given I open Image with Enter
      When I inspect the Remote SVG example
      Then a blue Python square sits left of a gold Rust circle with construction lines visible
      And the centered picture measures 96 pixels high inside a 480 by 180 frame
      And all four corners are rounded and all four borders measure one pixel
```

<!-- gallery-cases-end -->

```gherkin
Feature: Inspect the remote illustration

  Rule: The gallery shows one image. Image navigation belongs to the separate application example

    Scenario: Open Image
      Given I filter the English component gallery for image
      When I click Image
      Then I read "Image" and "Image and SVG image supported."
      And the only image uses "https://pub.lbkrs.com/files/202503/vEnnmgUM6bo362ya/sdk.svg"
      And no search icon, fallback, chart or chart controls appear
      And the image label names Python and Rust once each in visual order

    Scenario: Narrow the Image window
      Given the Image window measures 1141 by 1399
      And the complete Python and Rust artwork sits centered in a 480 by 180 frame
      When I resize the window to 640 by 760
      Then the same artwork stays centered in the 480 by 180 frame without a fallback
      And all four edges stay inside the frame and the frame stays inside the viewport
      And the picture keeps its 397 to 242 proportions at 96 pixels high

    Scenario: Widen the narrow Image window
      Given the Image window measures 640 by 760
      And the complete Python and Rust artwork sits centered in a 480 by 180 frame
      When I resize the window to 1320 by 1000
      Then the same artwork stays centered in the 480 by 180 frame without a fallback
      And all four edges stay inside the frame and the frame stays inside the viewport
      And the picture keeps its 397 to 242 proportions at 96 pixels high

    Scenario: Compare the visible headings and descriptions
      Given I open Image with Enter
      When I read the page and its only section from top to bottom
      Then each heading precedes its description in the same left column
        | Heading    | Description                                |
        | Image      | Image and SVG image supported.             |
        | Remote SVG | Loads and renders an SVG from a remote URL. |
      And the example follows the section description without overlap

    Scenario: Compare the complete artwork
      Given I open Image with Enter
      When I inspect the Remote SVG example
      Then a blue Python square sits left of a gold Rust circle with construction lines visible
      And the centered picture measures 96 pixels high inside a 480 by 180 frame
      And all four corners are rounded and all four borders measure one pixel
```

<a id="scenario-reference-1"></a>

### Kit reference – Remote artwork stays centered in its available space

```gherkin
Rule: Remote artwork stays centered in its available space
Scenario: Center the remote artwork
  Given the Remote SVG panel is visible
  When the image finishes loading
  Then the 96-pixel-high artwork sits at the horizontal and vertical center of the 180-pixel-high panel
  And the artwork retains its proportions
```

<a id="scenario-reference-2"></a>

### Kit reference – Image decorations identify each symbol separately

```gherkin
Rule: Image decorations identify each symbol separately
Scenario: Read the marks around the two symbols
  Given the remote picture has loaded in the light theme
  When I inspect the drawing at its displayed size
  Then faint diagonal hatching appears to the left of the blue panel
  And construction lines extend above and below the colored shapes
  And a black vertical measurement line appears at the right edge of the yellow circle
  And the inner frame leaves equal space above and below the complete artwork
```

## Scope

Use the [full gallery scenarios](#scenarios) for the shared setup and five cases.

## Invariants

The gallery shows one image. Image navigation belongs to the separate application example.

## Kit sections and images

[Measured page and section comparison](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Remote SVG | The image loads sdk.svg as remote content. Keep this distinct from a bundled interface icon. |

### Light · Remote SVG

[![Light · Remote SVG](../../../design/explorer-review/reference/light/35-image.jpg)](../../../design/explorer-review/reference/light/35-image.jpg)

<!-- end Kit sections -->

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

### Named acceptance checks

[Explorer sections](../../../checks/explorer-coverage/06-visuals.md#image) · [Reference images](../research/01-source.md#reference-images)

Record the actual observation and capture for each row in Local and signed Server modes.
Compare preview and detail. Report any missing example separately.
The observations below define expectations. They do not report product results.

Scalable Vector Graphics (SVG) is the image format in these examples.

| Named check | Expected observation | Source |
| --- | --- | --- |
| 01 Remote SVG | Load the remote vector file. The image sits in the center of a bordered frame 180 pixels high. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/image_story.rs#L51-L68) |

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
