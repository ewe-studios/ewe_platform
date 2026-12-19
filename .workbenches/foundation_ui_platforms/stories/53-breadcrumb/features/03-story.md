# Breadcrumb — Story

<!-- kit-reference-start -->
## Kit reference for Breadcrumb

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/breadcrumb_story.rs`.

Page title — **Breadcrumb**

Page description — “A breadcrumb navigation element that shows the current location in a hierarchy.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Shows the current location in a hierarchy. |
| Interactive | Earlier levels can respond to navigation clicks. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[ChevronRight](../../../design/kit-icons/chevron-right.svg) · [ChevronLeft](../../../design/kit-icons/chevron-left.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/chevron-right.svg" width="24" height="24" alt="ChevronRight"> | ChevronRight | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-left.svg" width="24" height="24" alt="ChevronLeft"> | ChevronLeft | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/08-breadcrumb.jpg](../../../design/explorer-review/reference/light/08-breadcrumb.jpg) | 1141 × 1399 | 203, 259, 359, 415 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 08-breadcrumb](../../../design/explorer-review/reference/light/08-breadcrumb.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Breadcrumb | 272 | 61 | 132 | 18 |
| A breadcrumb navigation element that shows the current location in a hierarchy. | 272 | 100 | 575 | 15 |
| Shows the current location in a hierarchy. | 272 | 179 | 229 | 11 |
| Interactive | 272 | 312 | 75 | 12 |
| Earlier levels can respond to navigation clicks. | 272 | 335 | 255 | 11 |

</details>

### Two independent trails

![Default and Interactive in Kit](../../../design/explorer-review/reference/light/08-breadcrumb.jpg)

Default occupies rows 203–259. Interactive occupies rows 359–415 before a selection.
Each example centers its trail in a 480-pixel column. A muted right chevron separates adjacent labels.
Default reads Home, Documents, Projects. Interactive reads Home, Documents, Projects, Current.
Only the final label of each trail has strong contrast. No label has a button frame.
Neither the upper trail nor the lower Home has a selection action. The initial view has no selection report.
A click on Documents, Projects or Current in the lower trail updates one centered line below it.
The gap above that line is 16 pixels. The text reads “Selected: ” followed by the clicked label.
Current remains the final label when the selection changes. Both trails retain their order and text.

```gherkin
Rule: An inactive crumb preserves the last selected location
Scenario: Keep the earlier selection after an inert click
  Given the lower trail reports "Selected: Current"
  When I click Documents in Default
  Then Interactive still reports "Selected: Current"
  And Default ends at Projects
```

### Pointer and keyboard behavior

Use the right chevron between items in a left-to-right window. Use the left chevron for a right-to-left window. Separators have no action.

### Open Breadcrumb from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/08-breadcrumb.jpg)

The desktop sidebar places **Breadcrumb** at position 8, counting Introduction as the first page.
Searching for `breadcrumb` leaves only **Breadcrumb**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

The upper trail exposes three text containers. The lower Home is also text. Only Documents, Projects and Current in the lower trail expose links.

### Path spacing and link targets

In the 1141 by 1399 pixel image, both paths center on x=698.
The visible upper text extends approximately from x=586 to 810. The lower text extends from x=547 to 848.
Each separator occupies a 14-pixel square. Keep six pixels on each side between the square and the adjacent text.
These spaces give each separator 26 pixels along the path. Leave both ends free of chevrons.
Kit `breadcrumb.rs` gives each path a separate navigation region.
Only a link gives the hand pointer. The final item uses the foreground color even when it has an action.

```gherkin
Rule: Breadcrumb navigation replaces the report and preserves current-location styling
Scenario Outline: Replace one report without moving the current location
  Given Interactive reports "Selected: <previous>"
  When I choose <link> in Interactive
  Then the only report reads "Selected: <link>"
  And Current keeps the strongest contrast in Interactive
  And Projects keeps the strongest contrast in Default

  Examples:
    | previous  | link      |
    | Current   | Documents |
    | Documents | Projects  |
    | Projects  | Current   |
```


### Projects in a 953 × 1038 light window

Select Projects in the lower trail. The upper frame spans x 271–936 and y 203–259.
Its trail centers at (604, 232). Projects stays dark there.
The lower frame spans y 359–457. Its trail centers at (604, 388).
Projects stays muted there and Current stays dark. The line `Selected: Projects` centers at (604, 428).

<!-- kit-reference-end -->

## Context

Follow a visible example from the component explorer.

The gallery registers [BreadcrumbStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L74). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/breadcrumb_story.rs#L51).

## Verbs (actions)

- Compare the paths. Choose each link and each plain label.
- Change the theme and reading direction.

## Scope

The [gallery cases](../checks/04-acceptance/gallery.feature) specify the exact descriptions, labels, actions and results.

## Laws

- Each path is a navigation landmark. A landmark lets a screen reader find related controls.
- Only Interactive exposes links. Its plain Home label does not start or change a selection.
- A link replaces the report below the Interactive path. The example stays on the same page.

## Invariants

Default ends at Projects. Interactive ends at Current. No Reset button or initial report appears.
Each section has a left-aligned heading and description above a bordered example.
Center each trail in its own example. Use plain text without button frames.
Use muted text except for the current location. Use muted chevrons between levels.

## Scenarios

```gherkin
Rule: A selection changes only the report

  Scenario: Start without a report
    Given I can open the component gallery
    When I open Breadcrumb
    Then Default shows Home, Documents and Projects
    And Interactive shows Home, Documents, Projects and Current
    And no selection report or Reset button appears

  Scenario: Report the first selection
    Given Interactive has no report
    When I choose Documents in Interactive
    Then the report reads “Selected: Documents” below Interactive

  Scenario: Replace a selection
    Given the report reads “Selected: Documents”
    When I choose Projects in Interactive
    Then the only report reads “Selected: Projects”

  Scenario: Select the last link
    Given the report reads “Selected: Projects”
    When I choose Current in Interactive
    Then the report reads “Selected: Current” and Current stays last

  Scenario: Leave the report unchanged
    Given the report reads “Selected: Projects”
    When I click Documents in Default
    Then the report still reads “Selected: Projects”
```

## Gallery acceptance checks

- **Default**. Home, Documents and Projects appear in that order with Projects last. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/breadcrumb_story.rs#L56-L64)
- **Interactive**. Activate Documents and read “Selected: Documents”. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/breadcrumb_story.rs#L67-L99)

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Path separators | Place muted ChevronRight between levels in left-to-right order. Use ChevronLeft for reversed direction. Separators are outside the link targets. |

### Light · Default, Interactive

[![Light · Default, Interactive](../../../design/explorer-review/reference/light/08-breadcrumb.jpg)](../../../design/explorer-review/reference/light/08-breadcrumb.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)

[Measured Kit layout and rejection checks](../checks/04-acceptance/visuals.md)
