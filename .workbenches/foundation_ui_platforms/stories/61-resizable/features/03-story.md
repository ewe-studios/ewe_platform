# Resizable — Story

<!-- kit-reference-start -->
## Kit reference for Resizable

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/resizable_story.rs`.

Page title — **Resizable**

Page description — “The resizable panels.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Nested Panels | Combines horizontal and vertical splits with constrained panel sizes. |
| Growing Panel | A flexible panel absorbs the space left by a constrained neighbor. |
| Flex Behavior | Compare fixed and growing panels while toggling visibility. |
| Programmatic Resize | Panel sizes can be changed by actions as well as dragging. |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/57-resizable.jpg](../../../design/explorer-review/reference/light/57-resizable.jpg) | 1141 × 1399 | 203, 220, 480, 739, 819, 836, 936, 953, 1352 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 57-resizable](../../../design/explorer-review/reference/light/57-resizable.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Resizable | 272 | 61 | 103 | 18 |
| The resizable panels. | 272 | 100 | 151 | 15 |
| Nested Panels | 272 | 156 | 103 | 12 |
| Combines horizontal and vertical splits with constrained panel sizes. | 272 | 179 | 381 | 11 |
| Left (120px .. | 306 | 243 | 93 | 16 |
| Right | 824 | 243 | 37 | 16 |
| Center | 456 | 244 | 48 | 12 |
| 300px) | 306 | 270 | 50 | 15 |
| Center | 306 | 503 | 48 | 12 |
| Growing Panel | 272 | 889 | 102 | 15 |
| Left 2 | 306 | 976 | 40 | 13 |
| Right (Grow) | 506 | 976 | 89 | 16 |

</details>

### Constrain both directions of a nested split

In Nested Panels, Left accepts 120 to 300 pixels of width. Bottom starts at 80 pixels and can grow past the printed 150 pixels. Keep Center and Right beside Left.

```gherkin
Rule: Nested splits enforce size limits on both axes
Scenario: Constrain both directions of a nested split
  Given the nested group has room for all panels
  When I drag the left divider beyond 300 pixels
  Then Left stops growing at 300 pixels
  And Bottom keeps its height
```

### Open Resizable from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/57-resizable.jpg)

The desktop sidebar places **Resizable** at position 57, counting Introduction as the first page.
Searching for `resizable` leaves only **Resizable**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

Hide Left and Use flex_none: ON precede the width controls.
Compact left → 100 and Reset left → 200 precede Compact right → 80 and Reset right → 200.


### Drag past the printed height

The live Mac window measures 953 × 1038 pixels. Nested Panels spans x 288–919 and y 220–819.
The top row has vertical rules at x 439 and 619. The two horizontal rules start at y 480 and 739.
Kit `resizable_story.rs` sets an 80-pixel minimum for Bottom. Remaining space limits its growth.

```gherkin
Rule: The bottom panel can grow beyond its label
Scenario: Grow Bottom beyond the label
  Given the lower divider starts at (590, 739)
  When I drag it up to (590, 620)
  Then Bottom occupies approximately 199 pixels below the divider
  And the label still reads “Bottom (80px .. 150px)”
  And the middle Center panel loses 119 pixels of height
  And the divider at y 480 and both vertical rules stay in place
```

Growing Panel is 400 pixels tall. Left 2 starts at 200 pixels and grows to 400. Right (Grow) takes the remainder.
Both remaining examples stand 200 pixels tall. Flex Behavior starts with Left visible and Use flex_none: ON.
Left starts at 200 and accepts 150–400 pixels. Right starts at 280 and accepts 200–400 pixels.
Hiding Left with fixed sides gives Center the released space. With growing sides, Right can take a share up to its limit.
Programmatic Resize offers 100 and 200 pixels for Left and 80 and 200 for Right. Center (grow) fills the remaining space.


### Keep the complete left label when it wraps

At 953 × 1038 pixels the upper left pane reads “Left (120px .. 300px)”.
The first line ends after the two periods. The second line reads “300px)”.
Both lines start near x 305. Keep the separate Center and Right labels aligned with the first line.


### Compare the requested and resulting right widths

The button reads “Compact right → 80”. The [live Kit measurements](../research/01-source.md#right-pane-minimum) show the 100-pixel minimum.
In the 953 × 1038 window, the frame spans x 288–919 and y 752–951.
The left divider stays at x 489. The right divider moves as follows.

| State | Divider x | Right width | Center width between dividers |
| --- | ---: | ---: | ---: |
| Initial | 719 | 200 | 230 |
| Compact right → 80 | 819 | 100 | 330 |
| Reset right → 200 | 719 | 200 | 230 |

### Lower panels at 1600 × 1200

Both frames run from x 288 to 1566. Each frame is 200 pixels high.
Align both control rows to the right above their frames.
In Flex Behavior, Hide Left precedes Use flex_none: ON. The initial dividers sit at x 489 and 1286.
In Programmatic Resize, the initial dividers sit at x 489 and 1366.
Keep Center in the upper frame and Center (grow) in the lower frame.

### Kit window at 1600 × 1200

![Flex Behavior and Programmatic Resize use different right pane widths.](../../../design/explorer-review/reference/states/kit-resizable-end.png)

<!-- kit-reference-end -->

## Context

Follow a visible example from the component explorer.

The gallery registers [ResizableStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L123). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L64).

[Section measurements, source dimensions and open visual checks](../checks/04-acceptance/visuals.md)

## Verbs (actions)

- Drag nested and growing dividers. Hide and restore Left with each growth setting.
- Compact and reset both sides independently.

## Scope

Run all 20 [gallery scenarios](../checks/04-acceptance/gallery.feature) in order of registration with a fresh fixture for each case.

## Laws

- Reset restores either outer pane to 200 pixels. Center absorbs the change.
- Keep the 80-pixel request and apply the 100-pixel [Kit minimum](../research/01-source.md#right-pane-minimum).

## Invariants

- The divider preserves each pane’s configured minimum.

## Scenarios

```gherkin
Rule: The left pane returns to 200 pixels

  Scenario: The left pane returns to 200 pixels
    Given The Programmatic Resize example shows a 100 pixel left pane after Compact left
    When I choose “Reset left → 200”
    Then The left pane returns to 200 pixels
```

```gherkin
Rule: The right pane measures 100 pixels

  Scenario: The right pane measures 100 pixels
    Given The Programmatic Resize example starts with a 200 pixel right pane
    When I choose “Compact right → 80”
    Then the right pane measures 100 pixels
    And Center gains 100 pixels while Left stays at 200 pixels
```

## Gallery acceptance checks

- **Nested Panels**. Move a nested divider and compare the two child sizes. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L71-L110)
- **Growing Panel**. Grow the open pane and check that the adjacent pane remains within its size limits. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L113-L134)
- **Flex Behavior**. Toggle the left pane and compare flexible sizing with fixed sizing. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L149-L217)
- **Programmatic Resize**. Exercise each Compact and Reset button. Compare each target pane width with the label. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L224-L296)

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Panel boundaries | Thin dividers separate labeled panes. The photograph shows no icon buttons on the dividers. |

### Light · Nested Panels, Growing Panel

[![Light · Nested Panels, Growing Panel](../../../design/explorer-review/reference/light/57-resizable.jpg)](../../../design/explorer-review/reference/light/57-resizable.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
