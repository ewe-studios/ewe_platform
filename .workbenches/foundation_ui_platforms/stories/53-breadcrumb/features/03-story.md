# Breadcrumb — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [BreadcrumbStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L74). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/breadcrumb_story.rs#L51).

## Verbs (actions)

- Compare the paths. Choose each link and each plain label.
- Change the theme and reading direction.

## Scope

The [gallery cases](#scenarios) specify the exact descriptions, labels, actions and results.

## Laws

- Each path is a navigation landmark. A landmark lets a screen reader find related controls.
- Only Interactive exposes links. Its plain Home label does not start or change a selection.
- A link replaces the report below the Interactive path. The example stays on the same page.

## Invariants

Default ends at Projects. Interactive ends at Current. No Reset button or initial report appears.
Each section has a left-aligned heading and description above a bordered example.
Center each trail in its own example. Use plain text without button frames.
Use muted text except for the current location. Use muted chevrons between levels.

<!-- kit-reference-start -->
## Kit reference for Breadcrumb

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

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

[See the scenarios for An inactive crumb preserves the last selected location](#scenario-reference-1).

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

[See the scenarios for Breadcrumb navigation replaces the report and preserves current-location styling](#scenario-reference-2).


### Projects in a 953 × 1038 light window

Select Projects in the lower trail. The upper frame spans x 271–936 and y 203–259.
Its trail centers at (604, 232). Projects stays dark there.
The lower frame spans y 359–457. Its trail centers at (604, 388).
Projects stays muted there and Current stays dark. The line `Selected: Projects` centers at (604, 428).

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Breadcrumb in the component gallery

  Rule: Default reads Home, Documents, Projects with Projects current

    Scenario: Open Breadcrumb
      Given I have the component gallery open
      When I open Breadcrumb
      Then Default reads Home, Documents, Projects with Projects current
      And Interactive adds Current after Projects and separates each level once
      And no Selected report appears until an active item is chosen

  Rule: No selection report appears and the four levels stay in order

    Scenario: Choose Home
      Given the interactive trail is visible
      When I choose Home
      Then no selection report appears and the four levels stay in order

  Rule: The report changes to Selected: Documents

    Scenario: Choose Documents
      Given no selection report appears
      When I choose Documents
      Then the report changes to Selected: Documents

  Rule: The report changes to Selected: Projects

    Scenario: Choose Projects
      Given Documents is selected
      When I choose Projects
      Then the report changes to Selected: Projects

  Rule: The report changes to Selected: Current and Current stays last

    Scenario: Activate Current
      Given Projects is selected
      When I activate Current
      Then the report changes to Selected: Current and Current stays last

  Rule: The report still reads Selected: Documents

    Scenario: Choose Home again
      Given the report reads Selected: Documents
      When I choose Home again
      Then the report still reads Selected: Documents

  Rule: The report stays Selected: Projects and both trails retain their original order

    Scenario: Click Documents in Default
      Given the report reads Selected: Projects
      When I click Documents in Default
      Then the report stays Selected: Projects and both trails retain their original order

  Rule: Two right chevrons separate Default and three separate Interactive

    Scenario: Count the separators
      Given the page reads left to right
      When I count the separators
      Then two right chevrons separate Default and three separate Interactive
      And Projects ends Default and Current ends Interactive without a trailing separator

  Rule: Home starts at the right edge and chevrons point left toward the current item

    Scenario: Switch to right-to-left layout
      Given the global direction control is available and the labels read left to right
      When I switch to right-to-left layout
      Then Home starts at the right edge and chevrons point left toward the current item

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | A breadcrumb navigation element that shows the current location in a hierarchy. |
        | Default | Shows the current location in a hierarchy. |
        | Interactive | Earlier levels can respond to navigation clicks. |

  Rule: Only Interactive exposes links named Documents, Projects and Current

    Scenario: Read the available links
      Given both paths are visible
      When I inspect the link names
      Then only Interactive exposes links named Documents, Projects and Current
      And neither section shows a Reset button

  Rule: Choose Home in Default. No report appears

    Scenario: Choose Home in Default
      Given no selection report appears
      When I click Home in Default
      Then no report appears

  Rule: Choose Projects in Default. No report appears

    Scenario: Choose Projects in Default
      Given no selection report appears
      When I click Projects in Default
      Then no report appears

  Rule: Each path stays centered in its own frame

    Scenario: Switch the theme
      Given I see both paths
      When I change the theme
      Then each path stays centered in its own frame
      And only Projects in Default and Current in Interactive use the foreground color
      And muted chevrons point to the next label

  Rule: Projects in Default has stronger contrast than Home and Documents

    Scenario: Compare the path text with its background
      Given both trails appear in their initial frames
      When I compare each label with its own frame
      Then Projects in Default has stronger contrast than Home and Documents
      And Current in Interactive has stronger contrast than Home, Documents and Projects
      And no label has its own button border or contrasting fill
```

<!-- gallery-cases-end -->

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

<a id="scenario-reference-1"></a>

### Kit reference – An inactive crumb preserves the last selected location

```gherkin
Rule: An inactive crumb preserves the last selected location
Scenario: Keep the earlier selection after an inert click
  Given the lower trail reports "Selected: Current"
  When I click Documents in Default
  Then Interactive still reports "Selected: Current"
  And Default ends at Projects
```

<a id="scenario-reference-2"></a>

### Kit reference – Breadcrumb navigation replaces the report and preserves current-location styling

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

## Gallery acceptance checks

- **Default**. Home, Documents and Projects appear in that order with Projects last. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/breadcrumb_story.rs#L56-L64)
- **Interactive**. Activate Documents and read “Selected: Documents”. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/breadcrumb_story.rs#L67-L99)

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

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
