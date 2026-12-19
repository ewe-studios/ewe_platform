# Toolbar gallery example

<!-- kit-reference-start -->
## Kit reference for Toolbar

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/toolbar_story.rs`.

Page title — **Toolbar**

Page description — “Groups commands and controls into one keyboard-navigable row.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Default | Keep document, history, and formatting commands in one compact editor toolbar. |
| Mixed controls | Select and Combobox inherit the same density while preserving their own popup behavior. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Plus](../../../design/kit-icons/plus.svg) · [Save](../../../design/kit-icons/save.svg) · [Undo2](../../../design/kit-icons/undo-2.svg) · [Redo2](../../../design/kit-icons/redo-2.svg) · [Search](../../../design/kit-icons/search.svg) · [RotateCw](../../../design/kit-icons/rotate-cw.svg) · [Settings2](../../../design/kit-icons/settings-2.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/plus.svg" width="24" height="24" alt="Plus"> | Plus | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/save.svg" width="24" height="24" alt="Save"> | Save | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/undo-2.svg" width="24" height="24" alt="Undo2"> | Undo2 | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/redo-2.svg" width="24" height="24" alt="Redo2"> | Redo2 | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/search.svg" width="24" height="24" alt="Search"> | Search | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/rotate-cw.svg" width="24" height="24" alt="RotateCw"> | RotateCw | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/settings-2.svg" width="24" height="24" alt="Settings2"> | Settings2 | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/81-toolbar.jpg](../../../design/explorer-review/reference/light/81-toolbar.jpg) | 1141 × 1399 | 251, 334, 434, 517 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 81-toolbar](../../../design/explorer-review/reference/light/81-toolbar.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Toolbar | 271 | 61 | 81 | 18 |
| Groups commands and controls into one keyboard-navigable row. | 272 | 100 | 474 | 15 |
| Default | 272 | 204 | 51 | 12 |
| Keep document, history, and formatting commands in one compact editor toolbar. | 272 | 227 | 458 | 11 |
| Inter | 764 | 288 | 28 | 10 |
| Mixed controls | 272 | 386 | 105 | 13 |
| Select and Combobox inherit the same density while preserving their own popup behavior. | 272 | 410 | 506 | 11 |

</details>

### Keep the command icons distinct

New uses Plus. Save uses the Save artwork. Undo2 and Redo2 point in opposite directions. The search field starts with Search. Refresh and settings use RotateCw and Settings2.

```gherkin
Rule: Toolbar commands keep distinct icons
Scenario: Keep the command icons distinct
  Given the toolbar is enabled
  When I change its size from Medium to Small
  Then the same commands remain in order
  And each icon stays centered in its own control
```

### Pointer and keyboard behavior

In a horizontal toolbar, Right moves forward and Left moves back. Reverse the two in a right-to-left layout.
Up and Down move within vertical toolbars. Wrap within the toolbar. Keep focus in place if no other command is reachable.

### Open Toolbar from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/81-toolbar.jpg)

The desktop sidebar places **Toolbar** at position 81, counting Introduction as the first page.
The filter `bar` returns Scrollbar, Sidebar, StatusBar, Toolbar in that order. Initially it opens Scrollbar.

```gherkin
Rule: The exact Toolbar title opens the toolbar gallery
Scenario: Choose Toolbar among matching titles
  Given the sidebar search contains "bar"
  When I choose the row named "Toolbar"
  Then the highlighted row, heading and status name all read "Toolbar"
  And the sidebar search still contains "bar"
  And the body shows the Toolbar example
```

### Live Kit observation on Mac

At Medium, Document groups New and Save. History groups Undo and Redo.
Formatting shows B on, I off and U off. Inter follows the three choices.
The second toolbar starts with Search and All markets. An unnamed menu precedes Refresh and Configure columns.


### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Default, empty font field | Font |


### Read the toolbar size menu

Kit `toolbar_story.rs` opens with Size: Medium. The menu lists XSmall, Small and Medium above one divider.
Disabled appears alone below it. This example has no Large choice.

```gherkin
Rule: Toolbar sizing preserves command availability
Scenario: Change the toolbar size without disabling its commands
  Given Medium is checked and Disabled is clear
  When I choose XSmall
  Then the trigger reads Size: XSmall
  And the size check moves from Medium to XSmall
  And Disabled stays clear
```

<!-- kit-reference-end -->

## Context

The Kit gallery registers [ToolbarStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L148) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

## Scenarios

```gherkin
Feature: Toolbar gallery example

  Rule: Bold stays pressed and the Market trigger shows Hong Kong

    Scenario: Choose a market with Bold pressed
      Given Bold is pressed and the Market list is open
      When I choose Hong Kong
      Then Bold stays pressed and the Market trigger shows Hong Kong
```

## Verbs (actions)

I choose Hong Kong.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I choose Hong Kong, Bold stays pressed and the Market trigger shows Hong Kong.

## Invariants

Selecting a market preserves the Bold state.

## Kit sections and images

[Section measurements and negative checks](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default | Plus precedes New. Save precedes Save. Undo2 and Redo2 follow the divider with Undo and Redo tooltips. B, I and U are letters. ChevronDown follows Inter. |
| Mixed controls | Search starts the query field. Market and Order status use trailing ChevronDown. RotateCw and Settings2 sit at the right with Refresh and Configure columns tooltips. |
| Size menu | Check identifies the chosen size and marks Disabled only when the rows are disabled. |

### Light · Default, Mixed controls

[![Light · Default, Mixed controls](../../../design/explorer-review/reference/light/81-toolbar.jpg)](../../../design/explorer-review/reference/light/81-toolbar.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and in-process Server modes. Verify the external signed Server separately.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Default.** Check New and Save in Document. Clear B, then press it again. Keep Inter selected. [toolbar_story.rs:161](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L161-L250)
- **Mixed controls.** Choose Hong Kong. Filter Order status with fill and confirm Filled. Type AAPL into Search. Keep both selections. [toolbar_story.rs:253](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/toolbar_story.rs#L253-L295)
