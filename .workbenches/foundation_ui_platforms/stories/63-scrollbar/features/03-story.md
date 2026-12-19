# Scrollbar — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [ScrollbarStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L125). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L110).

## Verbs (actions)

- Select TopLeft from Placement while BottomRight is active.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- The vertical track moves left and the horizontal track moves to the top.

## Invariants

- Moving one thumb preserves the offset on the other axis.

<!-- kit-reference-start -->
## Kit reference for Scrollbar

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/scrollbar_story.rs`.

Page title — **Scrollbar**

Page description — “Add scrollbar to a scrollable element.”

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/59-scrollbar.jpg](../../../design/explorer-review/reference/light/59-scrollbar.jpg) | 1141 × 1399 | 192 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 59-scrollbar](../../../design/explorer-review/reference/light/59-scrollbar.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Scrollbar | 272 | 61 | 96 | 18 |
| Add scrollbar to a scrollable element. | 272 | 100 | 266 | 12 |
| Options | 1066 | 158 | 49 | 14 |

</details>

### Keep horizontal overflow for a short dataset

Each row is 50 pixels high. Standard contains 5,000 rows at 3,000 pixels wide. Wide, Stress and Short use 10,000 pixels of width.
Their row counts are 100, 500,000 and 5 respectively.

[See the scenarios for Short lists still permit horizontal scrolling when content is wide](#scenario-reference-1).

### Open Scrollbar from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/59-scrollbar.jpg)

The desktop sidebar places **Scrollbar** at position 59, counting Introduction as the first page.
The filter `bar` returns Scrollbar, Sidebar, StatusBar, Toolbar in that order. Initially it opens Scrollbar.

[See the scenarios for The exact Scrollbar title opens the scrollbar gallery](#scenario-reference-2).

### Track the scrollbar after release

For a scrollbar that hides when idle, allow 300 milliseconds for appearance. Hover changes the thumb width over 300 milliseconds.
After the last scroll, drag or hover, the thumb stays visible for two seconds. It then fades for 500 milliseconds.
Returning the pointer during the idle period keeps the thumb visible.

Kit sources under `crates` — `component/src/theme/mod.rs`, `base/src/scrollbar.rs`.

### Live Kit observation on Mac

The page exposes Options. The scroll areas have no separate named buttons in the Mac reading.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Scrollbar in the component gallery

  Rule: Options sits above a bordered scrolling region

    Scenario: Open Scrollbar
      Given I have the component gallery open
      When I open Scrollbar
      Then Options sits above a bordered scrolling region
      And Item 0 starts the sequence of evenly spaced gray rows
      And the numbers increase by one without gaps
      And at 1141 by 1399 pixels the frame measures 854 by 1162 pixels
      And Item 0 through Item 22 fit above the clipped next strip

  Rule: Standard is checked and Wide, Stress and Short are available in that order

    Scenario: Open Dataset
      Given Options is open
      When I open Dataset
      Then Standard is checked and Wide, Stress and Short are available in that order
      And Dataset and Placement each have a right chevron
      And only BottomRight has a check in Placement

  Rule: The last row reads Item 99 and there is no Item 100

    Scenario: Scroll to the last row
      Given Wide is selected
      When I scroll to the last row
      Then the last row reads Item 99 and there is no Item 100

  Rule: The last row reads Item 499999

    Scenario: Scroll to the bottom of Stress
      Given Stress is selected
      When I scroll to the bottom of Stress
      Then the last row reads Item 499999

  Rule: The last row reads Item 4999

    Scenario: Scroll to the bottom of Standard
      Given Standard is selected
      When I scroll to the bottom of Standard
      Then the last row reads Item 4999

  Rule: Only Item 0 through Item 4 appear and vertical scrolling cannot expose another row

    Scenario: Select Short
      Given the window fits more than five rows
      When I select Short
      Then only Item 0 through Item 4 appear and vertical scrolling cannot expose another row
      And horizontal scrolling remains available

  Rule: The horizontal bar moves to the top and the vertical bar moves left

    Scenario: Change Placement to TopLeft
      Given Wide and BottomRight are selected
      When I change Placement to TopLeft
      Then the horizontal bar moves to the top and the vertical bar moves left

  Rule: The top bar stays and the vertical bar moves right

    Scenario: Choose TopRight
      Given TopLeft is selected
      When I choose TopRight
      Then the top bar stays and the vertical bar moves right

  Rule: The horizontal bar moves to the bottom and the vertical bar moves left

    Scenario: Choose BottomLeft
      Given TopRight is selected
      When I choose BottomLeft
      Then the horizontal bar moves to the bottom and the vertical bar moves left

  Rule: The bottom bar stays and the vertical bar moves right

    Scenario: Choose BottomRight
      Given BottomLeft is selected
      When I choose BottomRight
      Then the bottom bar stays and the vertical bar moves right
      And the selected dataset stays unchanged

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Scrollbar | Add scrollbar to a scrollable element. |

  Rule: Each row occupies 50 pixels vertically

    Scenario: Compare horizontal travel
      Given the viewport has the same width for each dataset
      When I compare the scrollable row sizes
      Then each row occupies 50 pixels vertically
      And Standard rows are 3000 pixels wide and Wide, Stress and Short rows are each 10000 pixels wide
```

<!-- gallery-cases-end -->

```gherkin
Rule: The vertical track moves left and the horizontal track moves to the top

  Scenario: The vertical track moves left and the horizontal track moves to the top
    Given The Wide data set overflows horizontally and vertically
    When I select TopLeft from Placement while BottomRight is active
    Then The vertical track moves left and the horizontal track moves to the top
```

```gherkin
Rule: The vertical movement leaves the horizontal offset at its new position

  Scenario: The vertical movement leaves the horizontal offset at its new position
    Given The Wide data set has a nonzero horizontal offset
    When I drag the vertical thumb
    Then The vertical movement leaves the horizontal offset at its new position
```

<a id="scenario-reference-1"></a>

### Kit reference – Short lists still permit horizontal scrolling when content is wide

```gherkin
Rule: Short lists still permit horizontal scrolling when content is wide
Scenario: Keep horizontal overflow for a short dataset
  Given the viewport is taller than 250 pixels and narrower than 10,000 pixels
  When I choose Short in Options
  Then Item 0 through Item 4 fit vertically
  And horizontal scrolling still exposes the rest of each row
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact Scrollbar title opens the scrollbar gallery

```gherkin
Rule: The exact Scrollbar title opens the scrollbar gallery
Scenario: Choose Scrollbar among matching titles
  Given the sidebar search contains "bar"
  When I choose the row named "Scrollbar"
  Then the highlighted row, heading and status name all read "Scrollbar"
  And the sidebar search still contains "bar"
  And the body shows the Scrollbar example
```

<a id="scenario-reference-3"></a>

### Measured gallery layout – Changing the dataset changes the available travel independently of placement

```gherkin
Rule: Changing the dataset changes the available travel independently of placement

  Scenario: Short fits vertically
    Given I use TopLeft with a viewport taller than five rows and its padding
    When I choose Short from Options then Dataset
    Then Item 0 through Item 4 fit without a vertical thumb
    And I can still scroll horizontally at the top
```

## Gallery acceptance checks

- **Track placement**. Check both track edges for each placement option below. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L33)
- **Datasets**. Check how each dataset affects overflow and the visible item range. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L127)
- **Top left**. The vertical track is left and the horizontal track is top. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L33)
- **Top right**. Both tracks appear along the top and right edges respectively for horizontal and vertical scrolling. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L33)
- **Bottom left**. The vertical track is left and the horizontal track is bottom. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L33)
- **Bottom right**. The vertical track is right and the horizontal track is bottom. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L33)
- **Standard**. Observe the ordinary thumb size for overflow on a standard dataset. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L127)
- **Wide**. Wide exposes a horizontal thumb when its content extends past the viewport. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L127)
- **Stress**. Stress keeps the final rows reachable and renders the visible range. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L127)
- **Short**. Short has no draggable thumb on an axis where the content fits. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/scrollbar_story.rs#L127)

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Options | Dataset and Placement have submenu chevrons. Check marks the active choice in each. The list itself uses numbered text rows. |

### Light · Options and the scrollable Item list

[![Light · Options and the scrollable Item list](../../../design/explorer-review/reference/light/59-scrollbar.jpg)](../../../design/explorer-review/reference/light/59-scrollbar.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)

## Measured gallery layout

Follow the [visual checks](../checks/04-acceptance/visuals.md) and all [twelve examples](#scenarios).
Run each example locally and through the in-process server.

[See the scenarios for Changing the dataset changes the available travel independently of placement](#scenario-reference-3).
