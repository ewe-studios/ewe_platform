# GridLayout — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [GridLayoutStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L97). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/grid_layout_story.rs#L304).

## Verbs (actions)

- Choose Reset layout.

## Scope

Run all 19 linked cases in both delivery modes. The two grids have independent state.

## Laws

- The original card bounds return.

## Invariants

- Cards occupy distinct cells when collision prevention is enabled.

<!-- kit-reference-start -->
## Kit reference for GridLayout

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/grid_layout_story.rs`.

Page title — **GridLayout**

Page description — “A grid whose items can be dragged and resized into place.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Dashboard | Drag a tile to move it and drag its corner to resize it. Click a tile, then use the arrow keys to move it and Shift with the arrow keys to resize it. |
| Drag Handle | Tiles move only by their header, leaving the body free for its own pointer interaction. |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/31-gridlayout.jpg](../../../design/explorer-review/reference/light/31-gridlayout.jpg) | 1141 × 1399 | 203, 451, 655, 755, 915, 1019, 1036 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 31-gridlayout](../../../design/explorer-review/reference/light/31-gridlayout.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| GridLayout | 272 | 61 | 119 | 22 |
| A grid whose items can be dragged and resized into place. | 272 | 100 | 421 | 15 |
| Dashboard | 272 | 156 | 77 | 12 |
| Drag a tile to move it and drag its corner to resize it. Click a tile, then use the arrow keys to move it and Shift with the arrow keys to resize it. | 272 | 170 | 784 | 28 |
| Vertical | 297 | 226 | 48 | 11 |
| Prevent collision | 546 | 226 | 104 | 11 |
| Reset layout | 928 | 226 | 78 | 14 |
| Free | 448 | 227 | 27 | 10 |
| Revenue | 306 | 280 | 54 | 10 |
| Orders | 722 | 280 | 43 | 10 |
| Visitors | 930 | 280 | 47 | 10 |
| Conversion | 722 | 383 | 71 | 11 |
| Up 12% from last week | 306 | 418 | 146 | 13 |
| Refunds | 306 | 487 | 52 | 11 |
| Inventory | 583 | 488 | 59 | 12 |
| Notes | 861 | 488 | 37 | 10 |
| Pinned | 861 | 527 | 73 | 18 |
| Locked in place: other tiles flow | 861 | 565 | 202 | 13 |
| Two need review | 306 | 575 | 107 | 10 |
| Three products low | 583 | 575 | 123 | 12 |
| around it | 861 | 588 | 56 | 11 |
| Rearrange a tile to see the saved layout. | 289 | 625 | 292 | 12 |
| Drag Handle | 272 | 708 | 89 | 15 |
| Orders | 722 | 787 | 43 | 11 |
| Revenue | 306 | 788 | 54 | 10 |
| Up 12% from last week | 306 | 878 | 146 | 13 |
| 312 awaiting shipment | 722 | 878 | 142 | 13 |
| Conversion | 583 | 943 | 71 | 11 |
| Visitors | 306 | 944 | 47 | 10 |

</details>

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `left` | Move Left | Shared | `base/src/grid_layout/mod.rs#L51` |
| `right` | Move Right | Shared | `base/src/grid_layout/mod.rs#L52` |
| `up` | Move Up | Shared | `base/src/grid_layout/mod.rs#L53` |
| `down` | Move Down | Shared | `base/src/grid_layout/mod.rs#L54` |
| `shift-left` | Shrink Width | Shared | `base/src/grid_layout/mod.rs#L55` |
| `shift-right` | Grow Width | Shared | `base/src/grid_layout/mod.rs#L56` |
| `shift-up` | Shrink Height | Shared | `base/src/grid_layout/mod.rs#L57` |
| `shift-down` | Grow Height | Shared | `base/src/grid_layout/mod.rs#L58` |
| `tab` | Select Next Item | Shared | `base/src/grid_layout/mod.rs#L59` |
| `shift-tab` | Select Previous Item | Shared | `base/src/grid_layout/mod.rs#L60` |
| `escape` | Cancel | Shared | `base/src/grid_layout/mod.rs#L61` |

### Keep the pinned tile in place

Notes reads “Pinned”. The six movable tiles show Revenue $48,210, Orders 1,284, Visitors 23,906, Conversion 5.4%, Refunds 18 and Inventory 92%.

[See the scenarios for Grid changes preserve the pinned tile position](#scenario-reference-1).

### Open GridLayout from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/31-gridlayout.jpg)

The desktop sidebar places **GridLayout** at position 31, counting Introduction as the first page.
Searching for `gridlayout` leaves only **GridLayout**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

Vertical starts selected. Horizontal and Free start clear. Prevent collision and One column both start off.

### Read the two grids by position

Kit `grid_layout_story.rs` counts columns and rows from zero. Each start gives column then row.
Each span gives width then height in cells. Dashboard uses twelve columns.

| Tile | Start | Span | Value | Detail |
| --- | --- | --- | --- | --- |
| Revenue | 0, 0 | 6 × 4 | $48,210 | Up 12% from last week |
| Orders | 6, 0 | 3 × 2 | 1,284 | 312 awaiting shipment |
| Visitors | 9, 0 | 3 × 2 | 23,906 | Peak at 14:00 |
| Conversion | 6, 2 | 6 × 2 | 5.4% | Target 6% |
| Refunds | 0, 4 | 4 × 3 | 18 | Two need review |
| Inventory | 4, 4 | 4 × 3 | 92% | Three products low |
| Notes | 8, 4 | 4 × 3 | Pinned | Locked in place: other tiles flow around it |

Revenue has a minimum span of 3 × 2. Conversion has a maximum span of 8 × 4.
Editable controls both dragging and resizing. One column changes presentation without replacing the saved grid.
Arrow keys move the selected tile. Hold Shift with an arrow to resize it.

[See the scenarios for The grid reports selections and retains the latest move](#scenario-reference-2).

Drag Handle has six columns. Revenue and Orders take three columns each across the first three rows.
Visitors and Conversion take two and four columns across the next two rows.
Drag from the muted header above the one-pixel rule. Body interaction leaves the tile in place.
The header has 16 pixels of horizontal padding and eight vertically. The body has 16 pixels on each side.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: GridLayout in the component gallery

  Rule: Dashboard supplies these exact card texts

    Scenario: Open GridLayout
      Given I have the component gallery open
      When I open GridLayout
      Then Dashboard supplies these exact card texts
        | Title | Value | Detail |
        | Revenue | $48,210 | Up 12% from last week |
        | Orders | 1,284 | 312 awaiting shipment |
        | Visitors | 23,906 | Peak at 14:00 |
        | Conversion | 5.4% | Target 6% |
        | Refunds | 18 | Two need review |
        | Inventory | 92% | Three products low |
        | Notes | Pinned | Locked in place: other tiles flow around it |
      And Drag Handle repeats only the first four cards
      And all cards except Notes have a lower right resize mark
      And the report reads “Rearrange a tile to see the saved layout.”

  Rule: Only Orders changes and the report includes “orders (6, 7) 3×2”

    Scenario: Drag Orders to an empty position
      Given Dashboard is editable in Free mode
      When I drag Orders seven rows down
      Then only Orders changes and the report includes “orders (6, 7) 3×2”

  Rule: The report includes “revenue (0, 0) 5×4” and Revenue keeps $48,210

    Scenario: Resize Revenue
      Given Revenue is selected
      When I drag its corner one column left
      Then the report includes “revenue (0, 0) 5×4” and Revenue keeps $48,210

  Rule: Notes keeps its position and the neighboring tiles still fit around it

    Scenario: Try to drag Notes
      Given Notes is pinned
      When I drag Notes three rows down in Free mode
      Then Notes keeps its position and the neighboring tiles still fit around it
      And Notes still shows “Pinned” and “Locked in place: other tiles flow around it” without a resize mark
      And the report reads “Selected: notes”

  Rule: All seven positions stay fixed and the report reads “Selected: orders”

    Scenario: Drop a tile onto an occupied space
      Given Prevent collision is enabled
      When I drag Orders three columns right onto Visitors in Free mode
      Then all seven positions stay fixed and the report reads “Selected: orders”

  Rule: The seven tiles fill one column in reading order without grips

    Scenario: Enable One column
      Given the layout has several columns
      When I enable One column
      Then the seven tiles fill one column in reading order without grips
      And dragging Orders leaves the sequence unchanged
      And switching One column off restores all seven original areas

  Rule: All seven areas stay fixed and the lower grid keeps its grips

    Scenario: Try to resize Inventory
      Given Editable is off in Free mode
      And dragging Orders seven rows down leaves all seven areas unchanged
      When I try to shrink Inventory by one column and one row
      Then all seven areas stay fixed and the lower grid keeps its grips

  Rule: The original seven tiles regain their positions and sizes

    Scenario: Choose Reset layout
      Given I shrink Revenue one column and move Orders seven rows down in Free mode
      When I choose Reset layout
      Then the original seven tiles regain their positions and sizes
      And Free stays active and the report reads “Selected: orders”

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | GridLayout | A grid whose items can be dragged and resized into place. |
        | Dashboard | Drag a tile to move it and drag its corner to resize it. Click a tile, then use the arrow keys to move it and Shift with the arrow keys to resize it. |
        | Drag Handle | Tiles move only by their header, leaving the body free for its own pointer interaction. |

  Rule: Vertical and Editable are active while Prevent collision and One column are clear

    Scenario: Read layout positions from zero
      Given the dashboard has just opened
      When I read layout positions from zero
      Then Vertical and Editable are active while Prevent collision and One column are clear
      And the seven tile bounds in grid units are
        | Tile | Column | Row | Width | Height |
        | Revenue | 0 | 0 | 6 | 4 |
        | Orders | 6 | 0 | 3 | 2 |
        | Visitors | 9 | 0 | 3 | 2 |
        | Conversion | 6 | 2 | 6 | 2 |
        | Refunds | 0 | 4 | 4 | 3 |
        | Inventory | 4 | 4 | 4 | 3 |
        | Notes | 8 | 4 | 4 | 3 |

  Rule: Revenue keeps three columns and two rows

    Scenario: Shrink Revenue beyond its minimum
      Given I shrink Revenue to three columns and two rows in Free mode
      When I shrink Revenue beyond its minimum
      Then Revenue keeps three columns and two rows

  Rule: Conversion keeps eight columns and four rows

    Scenario: Enlarge Conversion beyond its maximum
      Given I move Conversion to column 0 and row 7 in Free mode
      And I resize it to eight columns and four rows
      When I enlarge Conversion beyond its maximum
      Then Conversion keeps eight columns and four rows

  Rule: Free replaces Vertical and the original tile values remain

    Scenario: Select Free
      Given the modes are visible
      When I select Free
      Then Free replaces Vertical and the original tile values remain

  Rule: Only Horizontal is active and no tile value changes

    Scenario: Select Horizontal
      Given Free is selected
      When I select Horizontal
      Then only Horizontal is active and no tile value changes

  Rule: Orders advances one column without a size change

    Scenario: Press Right Arrow on Orders
      Given I shrink Visitors one column and move it right one column in Free mode
      And I click Orders at column 6 and row 0
      And Orders spans three columns and two rows with one empty column to its right
      When I press Right Arrow on Orders
      Then Orders advances one column without a size change
      And the saved layout includes “orders (7, 0) 3×2”

  Rule: Orders becomes four columns wide without changing its left edge

    Scenario: Press Shift and Right Arrow on Orders
      Given I shrink Visitors one column and move it right one column in Free mode
      And I click Orders at column 6 and row 0
      When I press Shift and Right Arrow on Orders
      Then Orders becomes four columns wide without changing its left edge

  Rule: None of the four tiles move

    Scenario: Drag a tile by its body
      Given the separate Drag Handle example has four tiles
      When I drag the Orders body five rows down
      Then none of the four tiles move

  Rule: Only lower Orders moves to column 3 and row 5 with size 3×3

    Scenario: Drag a header into an empty position
      Given the separate Drag Handle example has four tiles
      When I drag the Orders header five rows down
      Then only lower Orders moves to column 3 and row 5 with size 3×3
      And Dashboard keeps all seven positions and its initial report

  Rule: The report reads “Selected: orders”

    Scenario: Select Orders before moving any tile
      Given the dashboard has its original layout and no selection
      When I click Orders
      Then the report reads “Selected: orders”
```

<!-- gallery-cases-end -->

```gherkin
Rule: The original card bounds return

  Scenario: The original card bounds return
    Given The editable Dashboard contains a card that has moved
    When I choose Reset layout
    Then The original card bounds return
    And the report shows the selected tile if it still exists
```

```gherkin
Rule: The Dashboard cards occupy separate rows in one column

  Scenario: The Dashboard cards occupy separate rows in one column
    Given The Dashboard example has more than one card across
    When I enable One column
    Then The Dashboard cards occupy separate rows in one column
```

<a id="scenario-reference-1"></a>

### Kit reference – Grid changes preserve the pinned tile position

```gherkin
Rule: Grid changes preserve the pinned tile position
Scenario: Keep the pinned tile in place
  Given Editable is on
  When I try to drag Notes away from its cell
  Then Notes stays in its original cell
  And the other tiles retain their displayed values
```

<a id="scenario-reference-2"></a>

### Kit reference – The grid reports selections and retains the latest move

```gherkin
Rule: The grid reports selections and retains the latest move
Scenario: Read the first selection before moving a tile
  Given Dashboard says “Rearrange a tile to see the saved layout.”
  When I click Revenue
  Then the small muted line reads “Selected: revenue”
  And the seven tiles keep their positions

Scenario: Keep the last change visible
  Given I change the Dashboard layout
  When I select another tile without moving it
  Then the line still lists the latest positions and spans separated by centered dots
  And the pinned tile entry reads “notes (8, 4) 4×3”
```

## Gallery acceptance checks

- **Dashboard**. Check Vertical, Horizontal and Free separately. Verify collision prevention, the One column arrangement, and Reset layout independently. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/grid_layout_story.rs#L312-L356)
- **Drag Handle**. Drag from the handle and verify the card moves. Start outside the handle and verify the card stays in place. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/grid_layout_story.rs#L359-L385)

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Grid controls | A corner grip resizes editable tiles. Drag Handle restricts moving to the header. The story specifies no separate named drag icon. |

### Light · Dashboard, Drag Handle

[![Light · Dashboard, Drag Handle](../../../design/explorer-review/reference/light/31-gridlayout.jpg)](../../../design/explorer-review/reference/light/31-gridlayout.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)

[Section measurements, card content and visual rejection checks](../checks/04-acceptance/visuals.md)
