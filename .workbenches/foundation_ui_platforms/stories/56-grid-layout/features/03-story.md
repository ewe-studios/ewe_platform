# GridLayout — Story

<!-- kit-reference-start -->
## Kit reference for GridLayout

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/grid_layout_story.rs`.

Page title — **GridLayout**

Page description — “A grid whose items can be dragged and resized into place.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Dashboard | Drag a tile to move it and drag its corner to resize it. Click a tile,                          then use the arrow keys to move it and Shift with the arrow keys to                          resize it. |
| Drag Handle | Tiles move only by their header, leaving the body free for its own                          pointer interaction. |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/31-gridlayout.jpg](../../../design/explorer-review/reference/light/31-gridlayout.jpg) | 1141 × 1399 | 203, 451, 655, 755, 915, 1019, 1036 |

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

```gherkin
Scenario: Keep the pinned tile in place
  Given Editable is on
  When I try to drag Notes away from its cell
  Then Notes stays in its original cell
  And the other tiles retain their displayed values
```

### Open GridLayout from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/31-gridlayout.jpg)

The desktop sidebar places **GridLayout** at position 31, counting Introduction as the first page.
Searching for `gridlayout` leaves only **GridLayout**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

Vertical starts selected. Horizontal and Free start clear. Prevent collision and One column both start off.
<!-- kit-reference-end -->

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

## Scenarios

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

## Gallery acceptance checks

- **Dashboard**. Check Vertical, Horizontal and Free separately. Verify collision prevention, the One column arrangement, and Reset layout independently. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/grid_layout_story.rs#L312-L356)
- **Drag Handle**. Drag from the handle and verify the card moves. Start outside the handle and verify the card stays in place. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/grid_layout_story.rs#L359-L385)

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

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
