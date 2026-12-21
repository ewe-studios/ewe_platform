# Resizable — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [ResizableStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L123). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L64).

[Section measurements, source dimensions and open visual checks](../checks/04-acceptance/visuals.md)

## Verbs (actions)

- Drag nested and growing dividers. Hide and restore Left with each growth setting.
- Compact and reset both sides independently.

## Scope

Run all 20 [gallery scenarios](#scenarios) in order of registration with a fresh fixture for each case.

## Laws

- Reset restores either outer pane to 200 pixels. Center absorbs the change.
- Keep the 80-pixel request and apply the 100-pixel [Kit minimum](../research/01-source.md#right-pane-minimum).

## Invariants

- The divider preserves each pane’s configured minimum.

<!-- kit-reference-start -->
## Kit reference for Resizable

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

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

[See the scenarios for Nested splits enforce size limits on both axes](#scenario-reference-1).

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

[See the scenarios for The bottom panel can grow beyond its label](#scenario-reference-2).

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

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Resizable in the component gallery

  Rule: Nested Panels shows Left, Center and Right above a second Center and Bottom

    Scenario: Open Resizable
      Given I have the component gallery open
      When I open Resizable
      Then Nested Panels shows Left, Center and Right above a second Center and Bottom
      And Growing Panel, Flex Behavior and Programmatic Resize follow

  Rule: The left width stops at 120 pixels

    Scenario: Drag its edge past the minimum
      Given the nested left panel is visible
      When I drag its edge past the minimum
      Then the left width stops at 120 pixels

  Rule: Its width stops at 300 pixels

    Scenario: Drag beyond its maximum
      Given the left panel has room to grow
      When I drag beyond its maximum
      Then its width stops at 300 pixels

  Rule: The bottom height stops at 80 pixels

    Scenario: Drag its divider toward the bottom
      Given I have enlarged Bottom to 180 pixels
      When I drag its divider toward the bottom
      Then the bottom height stops at 80 pixels

  Rule: Moving the divider up 100 pixels increases Bottom from 80 to 180 pixels despite the printed range

    Scenario: Drag the bottom divider past the displayed 150 pixel limit
      Given Bottom is visible
      When I drag the bottom divider past the displayed 150 pixel limit
      Then moving the divider up 100 pixels increases Bottom from 80 to 180 pixels despite the printed range

  Rule: Right (Grow) loses 70 pixels without overlapping the divider

    Scenario: Widen Left 2
      Given Growing Panel is visible
      When I widen Left 2 from 200 to 270 pixels
      Then Right (Grow) loses 70 pixels without overlapping the divider

  Rule: Left disappears and Center takes the freed space while Right stays at 280 pixels

    Scenario: Choose Hide Left
      Given Use flex_none: ON is visible and Right starts at 280 pixels
      When I choose Hide Left
      Then Left disappears and Center takes the freed space while Right stays at 280 pixels

  Rule: Left returns at 200 pixels and Center shrinks while Right stays at 280 pixels

    Scenario: Choose Show Left
      Given Use flex_none: ON is visible and Left is hidden
      When I choose Show Left
      Then Left returns at 200 pixels and Center shrinks while Right stays at 280 pixels

  Rule: Left becomes 100 pixels wide and Center grows

    Scenario: Choose Compact left
      Given the programmatic controls are visible
      When I choose Compact left
      Then Left becomes 100 pixels wide and Center grows

  Rule: Left becomes 200 pixels wide

    Scenario: Choose Reset left
      Given I chose Compact left → 100
      When I choose Reset left
      Then Left becomes 200 pixels wide

  Rule: Right becomes 100 pixels wide

    Scenario: Choose Compact right
      Given the right side is at its starting width
      When I choose Compact right → 80
      Then Right becomes 100 pixels wide
      And Center grows by 100 pixels while Left stays at 200 pixels

  Rule: Right returns to 200 pixels

    Scenario: Choose Reset right
      Given I chose Compact right → 80
      When I choose Reset right
      Then Right returns to 200 pixels

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | The resizable panels. |
        | Nested Panels | Combines horizontal and vertical splits with constrained panel sizes. |
        | Growing Panel | A flexible panel absorbs the space left by a constrained neighbor. |
        | Flex Behavior | Compare fixed and growing panels while toggling visibility. |
        | Programmatic Resize | Panel sizes can be changed by actions as well as dragging. |

  Rule: Left (120px .. 300px), Center and Right share the first row

    Scenario: Compare the nested rows
      Given Nested Panels opens at full width
      When I read its panes from top to bottom
      Then Left (120px .. 300px), Center and Right share the first row
      And Left starts at 150 pixels and Right at 300 pixels
      And a second Center spans the next row above Bottom (80px .. 150px)

  Rule: Left 2 stops at 400 pixels and Right (Grow) occupies the remaining space

    Scenario: Reach the upper limit of Left 2
      Given Growing Panel has room for a 400 pixel left pane
      When I drag Left 2 past 400 pixels
      Then Left 2 stops at 400 pixels and Right (Grow) occupies the remaining space

  Rule: Left 2 stops at 200 pixels and Right (Grow) gains 200 pixels

    Scenario: Reach the lower limit of Left 2
      Given Left 2 is 400 pixels wide
      When I drag Left 2 below 200 pixels
      Then Left 2 stops at 200 pixels and Right (Grow) gains 200 pixels

  Rule: Switch to growing side panes. The control reads Use flex_none: OFF

    Scenario: Switch to growing side panes
      Given Flex Behavior shows Use flex_none: ON
      When I press Use flex_none: ON
      Then the control reads Use flex_none: OFF

  Rule: Center and Right each gain half the freed space

    Scenario: Hide the growing left pane
      Given Use flex_none: OFF is visible and Right has space to grow by 100 pixels
      When I choose Hide Left with Left at 200 pixels
      Then Center and Right each gain half the freed space
      And the control reads Show Left

  Rule: Left reappears before Center and both Center and Right shrink

    Scenario: Restore the growing left pane
      Given Use flex_none: OFF is visible and Left is hidden
      When I choose Show Left
      Then Left reappears before Center and both Center and Right shrink

  Rule: Compact left → 100 and Reset left → 200 precede Compact right → 80 and Reset right → 200

    Scenario: Read the programmatic controls
      Given Programmatic Resize is at its initial size
      When I read the control row
      Then Compact left → 100 and Reset left → 200 precede Compact right → 80 and Reset right → 200
      And Left and Right each occupy 200 pixels beside Center (grow)

  Rule: Right stops at 200 pixels and Center gains 80 pixels

    Scenario: Stop shrinking the fixed right pane
      Given Flex Behavior shows Use flex_none: ON with Left at 200 pixels and Right at 280 pixels
      When I drag the right divider 120 pixels toward the right edge
      Then Right stops at 200 pixels and Center gains 80 pixels
      And Left stays at 200 pixels
```

<!-- gallery-cases-end -->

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

<a id="scenario-reference-1"></a>

### Kit reference – Nested splits enforce size limits on both axes

```gherkin
Rule: Nested splits enforce size limits on both axes
Scenario: Constrain both directions of a nested split
  Given the nested group has room for all panels
  When I drag the left divider beyond 300 pixels
  Then Left stops growing at 300 pixels
  And Bottom keeps its height
```

<a id="scenario-reference-2"></a>

### Kit reference – The bottom panel can grow beyond its label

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

## Gallery acceptance checks

- **Nested Panels**. Move a nested divider and compare the two child sizes. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L71-L110)
- **Growing Panel**. Grow the open pane and check that the adjacent pane remains within its size limits. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L113-L134)
- **Flex Behavior**. Toggle the left pane and compare flexible sizing with fixed sizing. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L149-L217)
- **Programmatic Resize**. Exercise each Compact and Reset button. Compare each target pane width with the label. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/resizable_story.rs#L224-L296)

## Kit sections and images

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Panel boundaries | Thin dividers separate labeled panes. The photograph shows no icon buttons on the dividers. |

### Light · Nested Panels, Growing Panel

[![Light · Nested Panels, Growing Panel](../../../design/explorer-review/reference/light/57-resizable.jpg)](../../../design/explorer-review/reference/light/57-resizable.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
