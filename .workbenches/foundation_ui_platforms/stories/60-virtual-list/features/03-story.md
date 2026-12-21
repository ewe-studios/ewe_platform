# VirtualList — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [VirtualListStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L151). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L200).

## Verbs (actions)

- Choose Center 25.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- Row 25 appears centered vertically.

## Invariants

- Every visible item belongs to the selected data set.

<!-- kit-reference-start -->
## Kit reference for VirtualList

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/virtual_list_story.rs`.

Page title — **VirtualList**

Page description — “Add vertical or horizontal, or both scrollbars to a container,         and use `virtual_list` to render a large number of items.”

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/84-virtuallist.jpg](../../../design/explorer-review/reference/light/84-virtuallist.jpg) | 1141 × 1399 | 226 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 84-virtuallist](../../../design/explorer-review/reference/light/84-virtuallist.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| VirtualList | 271 | 61 | 110 | 18 |

</details>

### Center an indexed row

Items measure 100 by 30 pixels. The opening dataset has 5,000 rows and 100 columns. Explicitly choosing Standard sets 5,000 rows and 30 columns.
Wide uses 100 by 100, Stress uses 500,000 by 100 and Short uses 5 by 10. Axis offers Both, Vertical and Horizontal.

[See the scenarios for An indexed row can scroll to the center of the viewport](#scenario-reference-1).

### Open VirtualList from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/84-virtuallist.jpg)

The desktop sidebar places **VirtualList** at position 84, counting Introduction as the first page.
The filter `list` returns DescriptionList, List, VirtualList in that order. Initially it opens DescriptionList.

[See the scenarios for The exact VirtualList title opens virtual list examples](#scenario-reference-2).

### Live Kit observation on Mac

The controls read Dataset: Standard and Axis: Both. The four actions read Top, Row 50, Center 25 and Bottom in order.


### Read a partially visible row

These measurements use the live light Kit window at 953 × 1038 pixels. Keep both scrollbars available.
The toolbar spans x 466–936 and y 152–175. The range starts at x 271 above the grid.
The one-pixel frame spans x 271–936 and y 226–992. The first cell starts at (288, 243).
Each gray cell measures 100 × 30 pixels. Leave four pixels between cells in each direction.
Center the first six labels at x 338, 442, 546, 650, 754 and 858.
The first column gives the row number. Each row repeats 1, 2, 3, 4 and 5 beside it.

[See the scenarios for The visible range reflects the row reached by each scroll command](#scenario-reference-3).

Row 50 leaves a strip of row 49 at the top. The range includes rows with clipped labels.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: VirtualList in the component gallery

  Rule: The opening reply reads "Visible: 0..0" before layout

    Scenario: Open VirtualList
      Given I have the component gallery open
      When I open VirtualList
      Then the opening reply reads "Visible: 0..0" before layout
      And the next render at 1141 by 1399 reads "Visible: 0..34" before any interaction
      And Dataset shows Standard and Axis shows Both
      And Top, Row 50, Center 25 and Bottom follow in order
      And the first row reads row: 0 followed by 1, 2, 3 and successive column numbers
      And each later row increments its row number and repeats the column sequence

  Rule: Row 50 aligns with the top and row 51 follows

    Scenario: Choose Row 50
      Given Standard is open at Bottom
      When I choose Row 50
      Then row 50 aligns with the top and row 51 follows
      And the displayed visible range includes row 50

  Rule: Row 25 moves to the middle with 24 above and 26 below

    Scenario: Choose Center 25
      Given row 50 is at the top
      When I choose Center 25
      Then row 25 moves to the middle with 24 above and 26 below

  Rule: The last visible row is 4999

    Scenario: Choose Bottom
      Given the middle of Standard is visible
      When I choose Bottom
      Then the last visible row is 4999

  Rule: Row 0 returns to the top and the visible range starts at zero

    Scenario: Choose Top
      Given the last row is visible
      When I choose Top
      Then row 0 returns to the top and the visible range starts at zero

  Rule: The last row is 99 and the final column reads 99

    Scenario: Scroll to the far lower right
      Given Wide is selected with Both axes
      When I scroll to the far lower right
      Then the last row is 99 and the final column reads 99

  Rule: The last row is 499999 and adjacent row numbers remain consecutive

    Scenario: Choose Bottom in Stress
      Given Stress is selected
      When I choose Bottom in Stress
      Then the last row is 499999 and adjacent row numbers remain consecutive

  Rule: Rows 0 through 4 each show columns 1 through 9 and no extra row

    Scenario: Read the whole grid
      Given Short is selected
      When I read the whole grid
      Then rows 0 through 4 each show columns 1 through 9 and no extra row
      And horizontal scrolling reveals the last columns without moving the rows vertically

  Rule: Only the vertical scrollbar is available on Standard

    Scenario: Choose Vertical
      Given Both is selected
      When I choose Vertical
      Then only the vertical scrollbar is available on Standard

  Rule: Only the horizontal scrollbar is available

    Scenario: Choose Horizontal
      Given Both is selected with Wide data
      When I choose Horizontal
      Then only the horizontal scrollbar is available

  Rule: Both scrollbars return for Wide data

    Scenario: Choose Both
      Given Horizontal is selected
      When I choose Both
      Then both scrollbars return for Wide data

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Add vertical or horizontal, or both scrollbars to a container, and use `virtual_list` to render a large number of items. |

  Rule: Row: 0 precedes columns 1 through 99

    Scenario: Scroll across the first row
      Given the Standard dataset has just opened
      When I scroll across the first row
      Then row: 0 precedes columns 1 through 99

  Rule: The 5000 rows return with the row label and columns 1 through 29

    Scenario: Return to Standard
      Given Wide is selected
      When I return to Standard
      Then the 5000 rows return with the row label and columns 1 through 29

  Rule: Row: 499999 precedes columns 1 through 99

    Scenario: Scroll across the last row
      Given Stress is selected
      When I scroll across the last row
      Then row: 499999 precedes columns 1 through 99

  Rule: Each cell is 100 pixels wide and 30 pixels high

    Scenario: Measure the data cells
      Given the initial Standard grid is visible
      When I compare the first row label with its adjacent numbered cells
      Then each cell is 100 pixels wide and 30 pixels high

  Rule: Visible uses two periods between the first included index and the first excluded index

    Scenario: Read the range after scrolling
      Given the visible range has updated after a scroll
      When I compare Visible with the reported row interval
      Then Visible uses two periods between the first included index and the first excluded index
      And Bottom in Standard reports Visible: 4967..5000 at the reference size
      And a reported range of 50..60 includes row 50 through row 59 and excludes row 60
```

<!-- gallery-cases-end -->

```gherkin
Rule: Row 25 appears centered vertically

  Scenario: Row 25 appears centered vertically
    Given The Standard data set and Both axes are selected
    When I choose Center 25
    Then Row 25 appears centered vertically
```

```gherkin
Rule: Row 50 aligns with the padded top

  Scenario: Row 50 aligns with the padded top
    Given The Stress data set is selected in Vertical mode at Bottom
    When I choose Row 50
    Then Row 50 aligns with the padded top
```

<a id="scenario-reference-1"></a>

### Kit reference – An indexed row can scroll to the center of the viewport

```gherkin
Rule: An indexed row can scroll to the center of the viewport
Scenario: Center an indexed row
  Given Standard is active with vertical scrolling and a viewport shorter than 50 rows
  When I press Center 25
  Then row 25 moves to the vertical center
  And the Visible range includes row 25
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact VirtualList title opens virtual list examples

```gherkin
Rule: The exact VirtualList title opens virtual list examples
Scenario: Choose VirtualList among matching titles
  Given the sidebar search contains "list"
  When I choose the row named "VirtualList"
  Then the highlighted row, heading and status name all read "VirtualList"
  And the sidebar search still contains "list"
  And the body shows the VirtualList example
```

<a id="scenario-reference-3"></a>

### Kit reference – The visible range reflects the row reached by each scroll command

```gherkin
Rule: The visible range reflects the row reached by each scroll command
Scenario Outline: Read the range and the row together
  Given the original grid is open at 953 by 1038 pixels
  When I choose <action>
  Then the range reads <range>
  And the center of <label> lies near vertical pixel <center>

  Examples:
    | action    | range               | label     | center |
    | Top       | Visible: 0..23      | row: 0    | 258    |
    | Row 50    | Visible: 49..73     | row: 50   | 258    |
    | Center 25 | Visible: 14..38     | row: 25   | 609    |
    | Bottom    | Visible: 4977..5000 | row: 4999 | 963    |
```

## Gallery acceptance checks

- **Datasets and axes**. Check the four datasets and the three available axes below. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L91)
- **Scroll commands**. Check the four named scroll targets below. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L143)
- **Standard**. Standard displays the ordinary row sizes and reports a visible range. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L91)
- **Wide**. Wide enables content wider than the viewport. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L91)
- **Stress**. Stress supports jumps into the long dataset and reports the new visible range. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L91)
- **Short**. Short fits on at least one axis when the viewport is large enough. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L91)
- **Both**. Both permits movement in each overflowing direction. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L115)
- **Vertical**. Vertical selects only the vertical scrollbar. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L115)
- **Horizontal**. Horizontal selects only the horizontal scrollbar. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L115)
- **Top**. Top shows the first item. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L143)
- **Row 50**. Row 50 aligns row index 50 with the start. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L143)
- **Center 25**. Center 25 aligns row index 25 with the center. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L143)
- **Bottom**. Bottom shows the last item. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/virtual_list_story.rs#L143)

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Dataset and Axis | Check marks the selected entry in each menu. Initially Dataset shows Standard and Axis shows Both. Top, Row 50, Center 25 and Bottom are text buttons. The grid uses numeric cells. |

### Light · Dataset, Axis, Top, Row 50, Center 25, Bottom, Visible range and numbered grid

[![Light · Dataset, Axis, Top, Row 50, Center 25, Bottom, Visible range and numbered grid](../../../design/explorer-review/reference/light/84-virtuallist.jpg)](../../../design/explorer-review/reference/light/84-virtuallist.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)

Use the [Kit measurements and five grid states](../checks/04-acceptance/visuals.md) and [17 gallery examples](#scenarios).
Open Standard with 100 cells per row. Select Wide and return to Standard with 30 cells per row.
Run every example in local and in-process server modes.
