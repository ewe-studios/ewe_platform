# Dock — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [DockStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L91). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L217).

## Verbs (actions)

- Choose Restore layout.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- Preview returns to its saved position.

## Invariants

- Restoring a layout uses the saved arrangement.

<!-- kit-reference-start -->
## Kit reference for Dock

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/dock_story.rs`.

Page title — **Dock**

Page description — “Drag tabs between groups or towards an edge to split the workspace.”

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/panel-left.svg" width="24" height="24" alt="PanelLeft"> | PanelLeft | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/panel-left-open.svg" width="24" height="24" alt="PanelLeftOpen"> | PanelLeftOpen | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/panel-right.svg" width="24" height="24" alt="PanelRight"> | PanelRight | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/panel-right-open.svg" width="24" height="24" alt="PanelRightOpen"> | PanelRightOpen | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/panel-bottom.svg" width="24" height="24" alt="PanelBottom"> | PanelBottom | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/panel-bottom-open.svg" width="24" height="24" alt="PanelBottomOpen"> | PanelBottomOpen | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/maximize.svg" width="24" height="24" alt="Maximize"> | Maximize | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/minimize.svg" width="24" height="24" alt="Minimize"> | Minimize | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/ellipsis.svg" width="24" height="24" alt="Ellipsis"> | Ellipsis | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/close.svg" width="24" height="24" alt="Close"> | Close | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/25-dock.jpg](../../../design/explorer-review/reference/light/25-dock.jpg) | 1141 × 1399 | 176 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 25-dock](../../../design/explorer-review/reference/light/25-dock.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Dock | 272 | 61 | 55 | 18 |
| Drag tabs between groups or towards an edge to split the workspace. | 272 | 100 | 501 | 15 |
| Preview | 704 | 185 | 56 | 13 |
| Outline | 954 | 185 | 51 | 13 |
| Explorer | 268 | 187 | 52 | 14 |
| Search | 348 | 187 | 43 | 11 |
| Drop a tab near an edge | 492 | 229 | 174 | 16 |
| Drag the divider to resize the | 708 | 229 | 208 | 16 |
| Side docks resize | 958 | 229 | 125 | 13 |
| Drag this tab into the | 272 | 239 | 151 | 16 |
| to split this group. | 491 | 255 | 130 | 16 |
| from their inner edge | 957 | 255 | 152 | 16 |
| two center groups. | 707 | 257 | 135 | 14 |
| center to open it beside | 272 | 265 | 171 | 16 |
| and collapse from the | 958 | 281 | 156 | 16 |
| the editor. | 271 | 291 | 72 | 13 |
| tab bar. | 957 | 307 | 54 | 13 |
| Terminal | 525 | 1220 | 54 | 11 |
| Problems | 607 | 1220 | 59 | 11 |
| The bottom dock shares the workspace column. | 491 | 1272 | 347 | 16 |

</details>

### Move a tab into an existing group

Use the center of a tab group to join it. Use a group edge to split it. Resize side docks from the inner edge.

[See the scenarios for Dock tabs can join an existing tab group](#scenario-reference-1).

### Open Dock from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/25-dock.jpg)

The desktop sidebar places **Dock** at position 25, counting Introduction as the first page.
Searching for `dock` leaves only **Dock**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

Save layout starts enabled. Restore layout starts disabled. Options follows both controls. Tab groups expose separate Close and Collapse actions.

### Symbols by state

The left pair uses [PanelLeft](../../../design/kit-icons/panel-left.svg) and [PanelLeftOpen](../../../design/kit-icons/panel-left-open.svg). The right pair uses [PanelRight](../../../design/kit-icons/panel-right.svg) and [PanelRightOpen](../../../design/kit-icons/panel-right-open.svg).
The bottom pair uses [PanelBottom](../../../design/kit-icons/panel-bottom.svg) and [PanelBottomOpen](../../../design/kit-icons/panel-bottom-open.svg). Use [Maximize](../../../design/kit-icons/maximize.svg) to zoom in and [Minimize](../../../design/kit-icons/minimize.svg) to zoom out.
[Ellipsis](../../../design/kit-icons/ellipsis.svg) opens panel options. [Close](../../../design/kit-icons/close.svg) belongs to the tab.

Kit source under `crates/component/src` — `dock/tab_panel.rs`.

### Restore the original dock groups

Kit `dock_story.rs` requests these sizes before the available window space constrains them.
Read each tab group in order. Panel text starts 16 pixels inside its content area.

| Region | Tabs | Initial size |
| --- | --- | --- |
| Left | Explorer, Search | 220 pixels wide |
| Center left | Editor | Remaining center width |
| Center right | Preview | 320 pixels wide |
| Right | Outline | 200 pixels wide |
| Bottom | Terminal, Problems | 160 pixels tall |

The three outer docks can collapse. Dock toggle buttons start visible and tab close buttons start hidden.
Options lists Panel style, Lock layout, Tab close buttons, Collapsed bottom tab bar, Split divider lines and Dock toggle buttons.
Panel style offers Auto and Tab bar. Editor alone cannot close.

[See the scenarios for Reopening a dock tab restores its group](#scenario-reference-2).

Restore layout starts disabled. Saving again replaces the layout available to restore.

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Dock in the component gallery

  Rule: Explorer and Search share the left group, Outline occupies the right dock and Editor and Preview occupy separate central groups

    Scenario: Open Dock
      Given I have the component gallery open
      When I open Dock
      Then Explorer and Search share the left group, Outline occupies the right dock and Editor and Preview occupy separate central groups
      And Terminal and Problems share the bottom dock below Editor and Preview only
      And Explorer, Editor, Preview, Outline and Terminal each show one body
      And each group has one Ellipsis menu and the edge icons are PanelLeft, PanelRight and PanelBottom

  Rule: The body reads "Two panels can share one tab group."

    Scenario: Choose Search
      Given Explorer is active
      When I choose Search
      Then the body reads "Two panels can share one tab group."
      And Explorer remains selectable with its body hidden

  Rule: The bottom area reads "No problems detected." without replacing the editor

    Scenario: Choose Problems
      Given Terminal is active
      When I choose Problems
      Then the bottom area reads "No problems detected." without replacing the editor

  Rule: Explorer joins that tab group exactly once and Search remains on the left

    Scenario: Drag Explorer into the middle of the editor
      Given the layout is unlocked
      When I drag Explorer into the middle of the editor
      Then Explorer joins that tab group exactly once and Search remains on the left

  Rule: Two adjacent groups replace the single group

    Scenario: Drop one tab at the edge
      Given Explorer shares a group with Editor
      When I drop Explorer at the right edge of that group
      Then two adjacent groups replace the single group

  Rule: Editor gains 40 pixels as Preview loses 40 pixels and both retain their active tabs

    Scenario: Drag their divider
      Given two center groups are visible
      When I drag their divider 40 pixels to the right
      Then Editor gains 40 pixels as Preview loses 40 pixels and both retain their active tabs

  Rule: The center gains space and PanelRightOpen replaces PanelRight

    Scenario: Collapse the side dock
      Given the outline dock is expanded
      When I collapse the side dock
      Then the center gains space and PanelRightOpen replaces PanelRight
      And reopening Outline restores its original width

  Rule: The saved groups, active tabs and divider positions return

    Scenario: Choose Restore layout
      Given I saved a resized split with Search and Problems active
      And I selected Explorer and Terminal and moved Preview into Editor
      When I choose Restore layout
      Then the saved groups, active tabs and divider positions return

  Rule: The original grouping remains intact

    Scenario: Try to move a tab
      Given Lock layout is on
      When I try to move a tab
      Then the original grouping remains intact
      And the same drag succeeds after I unlock the layout

  Rule: Panel style offers Auto and Tab bar

    Scenario: Read the layout choices
      Given Options is open
      When I read the layout choices
      Then Panel style offers Auto and Tab bar
      And Tab bar gives Editor a strip and Auto restores its single title
      And Lock layout, Tab close buttons, Collapsed bottom tab bar, Split divider lines and Dock toggle buttons have independent marks

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Dock | Drag tabs between groups or towards an edge to split the workspace. |

      And Save layout, Restore layout and Options form one joined row at the right

  Rule: The left and right docks measure 220 and 200 pixels across

    Scenario: Compare the initial panel dimensions
      Given the default dock has enough space for the requested widths
      When I compare the initial panel dimensions
      Then the left and right docks measure 220 and 200 pixels across
      And the bottom dock measures 160 pixels high and Preview requests 320 pixels across
      And the 467 pixel center in the Kit image shows 217 pixels for Editor and 250 for Preview

  Rule: Each tab displays its own complete instruction

    Scenario: Read all seven tab bodies
      Given the default layout is visible
      When I read all seven tab bodies
      Then each tab displays its own complete instruction
        | Tab | Body |
        | Explorer | Drag this tab into the center to open it beside the editor. |
        | Search | Two panels can share one tab group. |
        | Outline | Side docks resize from their inner edge and collapse from the tab bar. |
        | Editor | Drop a tab near an edge to split this group. |
        | Preview | Drag the divider to resize the two center groups. |
        | Terminal | The bottom dock shares the workspace column. |
        | Problems | No problems detected. |

  Rule: Panel style is Auto and Lock layout and Tab close buttons are clear

    Scenario: Check Dock Options
      Given Dock has just opened
      When I check Dock Options
      Then Panel style is Auto and Lock layout and Tab close buttons are clear
      And Collapsed bottom tab bar, Split divider lines and Dock toggle buttons are checked

  Rule: Restore layout becomes available without moving the active panels

    Scenario: Save layout
      Given Restore layout is unavailable
      When I save layout
      Then Restore layout becomes available without moving the active panels

  Rule: Eligible tabs gain close crosses without changing their order

    Scenario: Enable Tab close buttons
      Given the layout is unlocked
      When I enable Tab close buttons
      Then eligible tabs gain close crosses without changing their order
      And Tab bar shows Close on all six closable tabs and never on Editor
      And closing Search keeps Explorer active

  Rule: The collapsed bottom tab strip disappears and the center gains height

    Scenario: Disable Collapsed bottom tab bar
      Given the bottom dock is collapsed with Terminal and Problems visible and both bodies hidden
      When I disable Collapsed bottom tab bar
      Then the collapsed bottom tab strip disappears and the center gains height

  Rule: The separator line disappears and both groups retain their widths

    Scenario: Disable Split divider lines
      Given both central groups are visible
      When I disable Split divider lines
      Then the separator line disappears and both groups retain their widths
      And dragging the divider still resizes both groups

  Rule: The edge toggles disappear without hiding the open panels

    Scenario: Disable Dock toggle buttons
      Given the dock edges show controls
      When I disable Dock toggle buttons
      Then the edge toggles disappear without hiding the open panels
```

<!-- gallery-cases-end -->

```gherkin
Rule: Preview returns to its saved position

  Scenario: Preview returns to its saved position
    Given The saved dock layout has Preview beside Editor and Preview has moved
    When I choose Restore layout
    Then Preview returns to its saved position
```

```gherkin
Rule: Restore layout is disabled

  Scenario: Restore layout is disabled
    Given I have not saved a layout in the current gallery session
    When I inspect Restore layout
    Then Restore layout is disabled
```

<a id="scenario-reference-1"></a>

### Kit reference – Dock tabs can join an existing tab group

```gherkin
Rule: Dock tabs can join an existing tab group
Scenario: Move a tab into an existing group
  Given Explorer and Editor are in separate groups
  When I drop the Explorer tab in the center of Editor
  Then Explorer and Editor share a tab strip
  And choosing either tab reveals its own content
```

<a id="scenario-reference-2"></a>

### Kit reference – Reopening a dock tab restores its group

```gherkin
Rule: Reopening a dock tab restores its group
Scenario: Restore a closed tab to its own group
  Given I save the initial workspace with Save layout
  And I turn on Tab close buttons and close Preview
  When I choose Restore layout
  Then Preview returns to the right of Editor in a separate center group
  And Preview reads “Drag the divider to resize the two center groups.”
  And Explorer and Search still share the left group
  And Terminal and Problems still share the bottom group
  And Outline occupies the right dock
```

## Gallery acceptance checks

- **Sample panes**. Verify the named sample panes below. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L37)
- **Panel arrangement**. Check a tab move, divider resize, close and side dock collapse independently. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L128)
- **Layout toolbar**. Check the saved layout and each style option below. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L232)
- **Explorer**. Select Explorer and check its pane title. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L37)
- **Search**. Select Search and check its pane title. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L37)
- **Outline**. Select Outline and check its pane title. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L37)
- **Editor**. Select Editor and check its pane title. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L37)
- **Preview**. Select Preview and check its pane title. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L37)
- **Terminal**. Select Terminal and check its pane title. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L37)
- **Problems**. Select Problems and check its pane title. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L37)
- **Save layout**. Save an arranged workspace. Restore becomes available. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L232)
- **Restore layout**. Restore a saved arrangement and compare pane positions and sizes. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L232)
- **Automatic panel style**. With Auto, verify the grouped tabs use their automatic panel style. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L256)
- **Tab bar style**. With Tab bar, verify the tabs use a visible bar. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L256)
- **Layout lock**. Try to move a tab with Lock layout enabled. Its placement stays fixed. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L256)
- **Tab close buttons**. Toggle Tab close buttons and compare their visibility. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L256)
- **Collapsed bottom bar**. Collapse the bottom dock with Collapsed bottom tab bar enabled. Its tab strip stays visible. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L256)
- **Divider lines**. Toggle Split divider lines and compare the pane boundaries. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L256)
- **Dock visibility**. Toggle Dock toggle buttons and compare which visibility buttons appear. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/dock_story.rs#L256)

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Dock edges | PanelLeft, PanelRight and PanelBottom represent open docks. PanelLeftOpen, PanelRightOpen and PanelBottomOpen restore the corresponding closed dock. |
| Tab bar controls | Ellipsis identifies the tab menu. Maximize and Minimize switch zoom. Close belongs only on closable tabs. |

### Light · Save layout and Options, Explorer and Search, Editor, Preview, Outline, Terminal and Problems

[![Light · Save layout and Options, Explorer and Search, Editor, Preview, Outline, Terminal and Problems](../../../design/explorer-review/reference/light/25-dock.jpg)](../../../design/explorer-review/reference/light/25-dock.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)

[Section measurements and visual checks](../checks/04-acceptance/visuals.md) distinguish the captured split from the requested width.

## Gallery contract

Run all 19 [gallery scenarios](#scenarios) in local and signed server modes.
Each run starts with a fresh Dock. The five visible bodies belong to Explorer, Editor, Preview, Outline and Terminal.
Save the current groups, sizes and active tabs. Change them before restoring. Reject a reset to startup defaults.
