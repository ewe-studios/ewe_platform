# Spinner — Gallery acceptance

## Context

Kit registers `SpinnerStory`. Open [the measured reference](../checks/04-acceptance/visuals.md) for placement and source dimensions.

## Actions

Open Spinner, compare motion, select each size and read each description in English.

## Scope

Run all ten examples in Local and signed Server modes. The gallery displays ongoing work without task controls.

## Laws

- L1. A size change affects all eight adjustable symbols and preserves the fixed Loader.
- L2. Motion preserves each center, shape and color.

## Invariants

- I1. Five sections contain nine symbols. Both Icon examples use the same broken ring.

<!-- kit-reference-start -->
## Kit reference for Spinner

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/spinner_story.rs`.

Page title — **Spinner**

Page description — “Displays an spinner showing the completion progress of a task.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | An indeterminate loading indicator. |
| Color | Use a color that suits the surrounding status. |
| Custom size | A fixed pixel size is also supported. |
| Icon | Replace the default spinner glyph. |
| Easing | Customize the rotation timing curve. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[LoaderCircle](../../../design/kit-icons/loader-circle.svg) · [Loader](../../../design/kit-icons/loader.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/loader-circle.svg" width="24" height="24" alt="LoaderCircle"> | LoaderCircle | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/loader.svg" width="24" height="24" alt="Loader"> | Loader | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/70-spinner.jpg](../../../design/explorer-review/reference/light/70-spinner.jpg) | 1141 × 1399 | 239, 288, 376, 425, 513, 610, 698, 747, 835, 884 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 70-spinner](../../../design/explorer-review/reference/light/70-spinner.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Spinner | 272 | 61 | 83 | 22 |
| Displays an spinner showing the completion progress of a task. | 272 | 100 | 454 | 15 |
| Default | 272 | 192 | 51 | 12 |
| An indeterminate loading indicator. | 271 | 215 | 194 | 11 |
| Color | 272 | 329 | 38 | 12 |
| Use a color that suits the surrounding status. | 272 | 352 | 249 | 11 |
| Custom size | 272 | 466 | 88 | 12 |
| A fixed pixel size is also supported. | 271 | 489 | 194 | 11 |
| Icon | 272 | 651 | 29 | 12 |
| Replace the default spinner glyph. | 272 | 674 | 188 | 11 |
| Easing | 272 | 788 | 46 | 15 |
| Customize the rotation timing curve. | 272 | 811 | 200 | 11 |

</details>

### Preserve the center during rotation

The default spinner turns once in 800 milliseconds with smooth acceleration and deceleration. The custom size is 64 pixels.
The Icon example uses LoaderCircle. Easing uses Loader with linear, bouncing and quintic ease-out motion in order.

[See the scenarios for Spinner rotation preserves the center](#scenario-reference-1).

### Open Spinner from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/70-spinner.jpg)

The desktop sidebar places **Spinner** at position 70, counting Introduction as the first page.
Searching for `spinner` leaves only **Spinner**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

At Medium the dark spoke symbol centers at (698,264). Blue and green spokes sit at x=686 and 710 at y=401.
The large dark example centers at (698,562). The two open rings sit at x=686 and 710 at y=723.
The first ring is dark and the second is blue-green. The final three spoke symbols center at x=674, 698 and 722 at y=860.


### Compare direction within the Easing row

Kit `spinner_story.rs` uses Loader for all three timing examples.
The period is 800 milliseconds. Read these positions relative to the start of each symbol.
The middle symbol travels one turn forward and then retraces that turn within the same period.
The last symbol covers almost all its rotation early. Its remaining fraction equals the fifth power of the remaining time fraction.

[See the scenarios for Spinner examples rotate by different amounts over the same time](#scenario-reference-2).

At 600 milliseconds the left symbol reaches three quarters of a turn.
The middle symbol passes halfway on its return. The right symbol has only one part in 1024 left.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Spinner in the component gallery

  Rule: Each mode shows the same nine indeterminate symbols

    Scenario: Open Spinner
      Given I have the component gallery open
      When I open Spinner
      Then Default, Color, Custom size, Icon and Easing appear in order
      And the rows contain exactly 1, 2, 1, 2 and 3 symbols respectively
      And Size: Medium is selected without Start, Finish or Reset controls
      And the default indicator rotates without displaying a completion percentage

    Scenario: Compare one rotation
      Given all spinner examples are visible
      When I observe one 800 millisecond cycle
      Then Color shows a blue Loader followed by a green Loader
      And the 64 pixel Loader in Custom size rotates around its center
      And Easing shows three Loaders with linear, bouncing ease-in-out and quintic ease-out motion in order

    Scenario: Observe the next cycle
      Given the nine symbols have completed one 800 millisecond cycle
      When I observe the next 100 milliseconds
      Then each symbol repeats its position from 100 milliseconds into the first cycle
      And all nine centers and colors stay unchanged

    Scenario Outline: Change the page size from <start> to <choice>
      Given the open size menu shows only <start> checked
      And the fixed Loader measures 64 pixels across
      When I select <choice>
      Then the menu closes
      And the toolbar reads "Size: <choice>"
      And each of the eight adjustable symbols measures <side> pixels across
      And Custom size remains 64 pixels across
      And all nine symbols retain their shapes and colors

      Examples:
        | start  | choice | side |
        | Medium | XSmall | 12   |
        | XSmall | Small  | 14   |
        | Small  | Large  | 24   |
        | Large  | Medium | 16   |

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Displays an spinner showing the completion progress of a task. |
        | Default | An indeterminate loading indicator. |
        | Color | Use a color that suits the surrounding status. |
        | Custom size | A fixed pixel size is also supported. |
        | Icon | Replace the default spinner glyph. |
        | Easing | Customize the rotation timing curve. |

    Scenario: Compare both rotating shapes
      Given the Icon row is visible
      When I compare both rotating shapes
      Then both show LoaderCircle, first in the foreground color and then in cyan
      And the Default Loader has eight spokes instead of a ring

    Scenario: Compare shapes with reduced motion
      Given Spinner is open with reduced motion enabled
      When I observe the symbols for 900 milliseconds
      Then all nine symbols retain their shapes and colors without rotation
```

<!-- gallery-cases-end -->

```gherkin
Feature: Spinner in the component gallery

  Rule: Each mode shows the same nine indeterminate symbols

  Scenario: Open Spinner
    Given I have the component gallery open
    When I open Spinner
    Then Default, Color, Custom size, Icon and Easing appear in order
    And the rows contain exactly 1, 2, 1, 2 and 3 symbols respectively
    And Size: Medium is selected without Start, Finish or Reset controls
    And the default indicator rotates without displaying a completion percentage

  Scenario: Compare one rotation
    Given all spinner examples are visible
    When I observe one 800 millisecond cycle
    Then Color shows a blue Loader followed by a green Loader
    And the 64 pixel Loader in Custom size rotates around its center
    And Easing shows three Loaders with linear, bouncing ease-in-out and quintic ease-out motion in order

  Scenario: Observe the next cycle
    Given the nine symbols have completed one 800 millisecond cycle
    When I observe the next 100 milliseconds
    Then each symbol repeats its position from 100 milliseconds into the first cycle
    And all nine centers and colors stay unchanged

  Scenario Outline: Change the page size from <start> to <choice>
    Given the open size menu shows only <start> checked
    And the fixed Loader measures 64 pixels across
    When I select <choice>
    Then the menu closes
    And the toolbar reads "Size: <choice>"
    And each of the eight adjustable symbols measures <side> pixels across
    And Custom size remains 64 pixels across
    And all nine symbols retain their shapes and colors

    Examples:
      | start  | choice | side |
      | Medium | XSmall | 12   |
      | XSmall | Small  | 14   |
      | Small  | Large  | 24   |
      | Large  | Medium | 16   |

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Displays an spinner showing the completion progress of a task. |
      | Default | An indeterminate loading indicator. |
      | Color | Use a color that suits the surrounding status. |
      | Custom size | A fixed pixel size is also supported. |
      | Icon | Replace the default spinner glyph. |
      | Easing | Customize the rotation timing curve. |

  Scenario: Compare both rotating shapes
    Given the Icon row is visible
    When I compare both rotating shapes
    Then both show LoaderCircle, first in the foreground color and then in cyan
    And the Default Loader has eight spokes instead of a ring

  Scenario: Compare shapes with reduced motion
    Given Spinner is open with reduced motion enabled
    When I observe the symbols for 900 milliseconds
    Then all nine symbols retain their shapes and colors without rotation

```

<a id="scenario-reference-1"></a>

### Kit reference – Spinner rotation preserves the center

```gherkin
Rule: Spinner rotation preserves the center
Scenario: Preserve the center during rotation
  Given the three Easing examples are visible
  When I follow their motion through one cycle
  Then the first rotates at a constant rate
  And the second reverses direction
  And the third slows toward the end
  And each center remains fixed
```

<a id="scenario-reference-2"></a>

### Kit reference – Spinner examples rotate by different amounts over the same time

```gherkin
Rule: Spinner examples rotate by different amounts over the same time
Scenario: Distinguish three rotations at the midpoint
  Given motion is enabled and the three Easing symbols start together
  When 400 milliseconds elapse
  Then the left symbol has turned halfway
  And the middle symbol reaches its original orientation and reverses
  And the right symbol has completed 31 of 32 equal parts of a turn
  And the centers remain fixed
```

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default, Color and Custom size | Loader rotates as radial strokes. Color shows blue then green. Custom size uses a fixed 64-pixel Loader. |
| Icon and Easing | LoaderCircle forms a broken ring in foreground then cyan. Easing shows three Loader symbols with linear, bouncing ease-in-out and quintic ease-out motion. |

### Light · Default, Color, Custom size, Icon, Easing

[![Light · Default, Color, Custom size, Icon, Easing](../../../design/explorer-review/reference/light/70-spinner.jpg)](../../../design/explorer-review/reference/light/70-spinner.jpg)

<!-- end Kit sections -->

## Verification

Run the same example in Local and signed Server modes. Compare the complete visible result and action count.
Check all scenarios against their stated results. Record any difference before visual review.

[Story](../STORY.md) · [Proposed plan](../plans/03-story.md) · [Source evidence](../research/01-source.md) · [Writing check](../checks/01-coverage/check.md)

[Kit visual references](../research/01-source.md#reference-images)

## Named acceptance checks

Open each section in both delivery modes. Exercise its named controls and record the actual result beside the expected observation.
Keep a capture for each layout. The source links identify examples only.

| Section | Expected observation | Source |
| --- | --- | --- |
| Default | Loading starts with one rotating symbol. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L64-L67) |
| Color | Blue precedes green. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L70-L74) |
| Custom size | The custom symbol uses its requested size. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L77-L80) |
| Icon | LoaderCircle replaces the default symbol. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L83-L96) |
| Easing | The three curves repeat every 800 milliseconds. | [Kit](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/spinner_story.rs#L99-L119) |
