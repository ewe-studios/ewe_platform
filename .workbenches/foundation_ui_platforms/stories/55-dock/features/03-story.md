# Dock — Story

<!-- kit-reference-start -->
## Kit reference for Dock

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/dock_story.rs`.

Page title — **Dock**

Page description — “Drag tabs between groups or towards an edge to split the workspace.”

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/25-dock.jpg](../../../design/explorer-review/reference/light/25-dock.jpg) | 1141 × 1399 | 176 |

### Move a tab into an existing group

Use the center of a tab group to join it. Use a group edge to split it. Resize side docks from the inner edge.

```gherkin
Scenario: Move a tab into an existing group
  Given Explorer and Editor are in separate groups
  When I drop the Explorer tab in the center of Editor
  Then Explorer and Editor share a tab strip
  And choosing either tab reveals its own content
```

### Open Dock from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/25-dock.jpg)

The desktop sidebar places **Dock** at position 25, counting Introduction as the first page.
Searching for `dock` leaves only **Dock**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

Save layout starts enabled. Restore layout starts disabled. Options follows both controls. Tab groups expose separate Close and Collapse actions.
<!-- kit-reference-end -->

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

## Scenarios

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

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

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

Run all 19 [gallery scenarios](../checks/04-acceptance/gallery.feature) in local and signed server modes.
Each run starts with a fresh Dock. The five visible bodies belong to Explorer, Editor, Preview, Outline and Terminal.
Save the current groups, sizes and active tabs. Change them before restoring. Reject a reset to startup defaults.
