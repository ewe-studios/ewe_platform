# VirtualList — Story

<!-- kit-reference-start -->
## Kit reference for VirtualList

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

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

```gherkin
Rule: An indexed row can scroll to the center of the viewport
Scenario: Center an indexed row
  Given Standard is active with vertical scrolling and a viewport shorter than 50 rows
  When I press Center 25
  Then row 25 moves to the vertical center
  And the Visible range includes row 25
```

### Open VirtualList from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/84-virtuallist.jpg)

The desktop sidebar places **VirtualList** at position 84, counting Introduction as the first page.
The filter `list` returns DescriptionList, List, VirtualList in that order. Initially it opens DescriptionList.

```gherkin
Rule: The exact VirtualList title opens virtual list examples
Scenario: Choose VirtualList among matching titles
  Given the sidebar search contains "list"
  When I choose the row named "VirtualList"
  Then the highlighted row, heading and status name all read "VirtualList"
  And the sidebar search still contains "list"
  And the body shows the VirtualList example
```

### Live Kit observation on Mac

The controls read Dataset: Standard and Axis: Both. The four actions read Top, Row 50, Center 25 and Bottom in order.


### Read a partially visible row

These measurements use the live light Kit window at 953 × 1038 pixels. Keep both scrollbars available.
The toolbar spans x 466–936 and y 152–175. The range starts at x 271 above the grid.
The one-pixel frame spans x 271–936 and y 226–992. The first cell starts at (288, 243).
Each gray cell measures 100 × 30 pixels. Leave four pixels between cells in each direction.
Center the first six labels at x 338, 442, 546, 650, 754 and 858.
The first column gives the row number. Each row repeats 1, 2, 3, 4 and 5 beside it.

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

Row 50 leaves a strip of row 49 at the top. The range includes rows with clipped labels.

<!-- kit-reference-end -->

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

## Scenarios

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

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Dataset and Axis | Check marks the selected entry in each menu. Initially Dataset shows Standard and Axis shows Both. Top, Row 50, Center 25 and Bottom are text buttons. The grid uses numeric cells. |

### Light · Dataset, Axis, Top, Row 50, Center 25, Bottom, Visible range and numbered grid

[![Light · Dataset, Axis, Top, Row 50, Center 25, Bottom, Visible range and numbered grid](../../../design/explorer-review/reference/light/84-virtuallist.jpg)](../../../design/explorer-review/reference/light/84-virtuallist.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)

Use the [Kit measurements and five grid states](../checks/04-acceptance/visuals.md) and [17 gallery examples](../checks/04-acceptance/gallery.feature).
Open Standard with 100 cells per row. Select Wide and return to Standard with 30 cells per row.
Run every example in local and in-process server modes.
