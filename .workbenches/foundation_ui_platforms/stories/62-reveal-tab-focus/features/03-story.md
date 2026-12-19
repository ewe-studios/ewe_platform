# RevealTabFocus — Story

<!-- kit-reference-start -->
## Kit reference for RevealTabFocus

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/reveal_tab_focus_story.rs`.

Page title — **Reveal Tab Focus**

Page description — “Scroll areas keep the focused control in view during keyboard navigation.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Nested scroll areas | Click Field 1, then press Tab or Shift+Tab. Fields 5–10 scroll inside the form. |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/58-reveal-tab-focus.jpg](../../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg) | 1141 × 1399 | 203, 460 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 58-reveal-tab-focus](../../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Reveal Tab Focus | 272 | 61 | 185 | 18 |
| Scroll areas keep the focused control in view during keyboard navigation. | 272 | 100 | 526 | 15 |
| Nested scroll areas | 272 | 156 | 137 | 12 |
| Field 1 | 519 | 243 | 39 | 10 |

</details>

### Keep focus visible across nested scrolling

Use Field 1 as the starting point. Fields 5 through 10 use the inner 112-pixel scrolling area. Tab moves forward. Shift+Tab moves backward.

```gherkin
Rule: Keyboard focus remains visible in nested scroll areas
Scenario: Keep focus visible across nested scrolling
  Given I reach Field 10 by tabbing through the inner area
  When I press Shift+Tab
  Then Field 9 receives focus
  And its focus indicator is visible inside both scroll areas
```

### Open Reveal Tab Focus from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg)

The desktop sidebar places **Reveal Tab Focus** at position 58, counting Introduction as the first page.
Searching for `reveal tab focus` leaves only **Reveal Tab Focus**. Keep the heading and status name equal to the selected row.

### Live Kit observation on Mac

The first fourteen fields expose consecutive names from Value 1 through Value 14. Keep the numeric order across the visible boundary.


### Follow focus into and out of the six inner fields

In the live 953 × 1038 light window, the visible form spans x 412–795 and y 220–443.
The first four inputs span x 496–775. Their top edges are at y 232, 276, 320 and 364.
The inner frame begins at (424, 408). Only part of Field 5 appears at first.
Kit `reveal_tab_focus_story.rs` gives the outer area a maximum width of 384 pixels and a height of 224.
Each 64-pixel label precedes its input by eight pixels. The 112-pixel inner frame uses a one-pixel border.
Leave 12 pixels between rows and 16 pixels for scrolling on the inner right edge.

The Kit field order gives these navigation examples. The live sequence below covers both scrolling areas. The placeholders run from Value 1 through Value 14.

```gherkin
Rule: Tab navigation reveals the focused input across scroll boundaries
Scenario Outline: Cross a scroll boundary with the keyboard
  Given Field <start> has focus with its full input visible
  When I press <key>
  Then Field <end> has focus and its full input is visible
  And the focused input belongs to the <area> area
  And all fourteen fields keep their values

  Examples:
    | start | key       | end | area  |
    | 4     | Tab       | 5   | inner |
    | 5     | Shift+Tab | 4   | outer |
    | 9     | Tab       | 10  | inner |
    | 10    | Tab       | 11  | outer |
    | 11    | Shift+Tab | 10  | inner |
    | 14    | Shift+Tab | 13  | outer |
```


### Track both scroll positions in the live Mac window

Start in Field 1. Five presses of Tab put focus in Field 6 near y 428.
The inner frame now starts at y 359. Its first two rows are Field 5 and Field 6.
After three more presses, Field 9 has focus near y 428. The inner frame starts at y 333.
Field 7 is partly visible above Field 8. The page heading and outer card stay in place.

```gherkin
Rule: Focus can return to the inner form while the outer form stays in place
Scenario: Return to the inner form without moving the outer form
  Given I tab from Field 9 through Field 10 to Field 11
  And the inner frame spans y 288–399 with Field 10 above Field 11
  When I press Shift+Tab
  Then the focus ring moves from Field 11 near y 428 to Field 10 near y 383
  And the inner frame stays at y 288–399
  And Field 11 remains fully visible below the frame
```

<!-- kit-reference-end -->

## Context

Follow a visible example from the component explorer.

The gallery registers [RevealTabFocusStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L124). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/reveal_tab_focus_story.rs#L65).

## Verbs (actions)

- Press Shift+Tab.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- Field 9 receives focus and appears in the inner viewport.

## Invariants

- Revealing a field preserves keyboard focus on that field.

## Scenarios

```gherkin
Rule: Field 9 receives focus and appears in the inner viewport

  Scenario: Field 9 receives focus and appears in the inner viewport
    Given Field 10 has focus inside Nested scroll areas
    When I press Shift+Tab
    Then Field 9 receives focus and appears in the inner viewport
```

```gherkin
Rule: Focus reaches Field 11 and the outer viewport exposes it

  Scenario: Focus reaches Field 11 and the outer viewport exposes it
    Given Field 10 has focus and Field 11 is below the outer viewport
    When I press Tab
    Then Focus reaches Field 11 and the outer viewport exposes it
```

## Gallery acceptance checks

- **Nested scroll areas**. Traverse Fields 1 through 14 forward and backward. Each field is visible when focused, including Fields 5 through 10 inside the nested form. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/reveal_tab_focus_story.rs#L67-L101)

[Section measurements and negative checks](../checks/04-acceptance/visuals.md)

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Nested scroll areas | Numbered labels and inputs identify the focus targets. No dedicated focus icon appears. |

### Light · Nested scroll areas

[![Light · Nested scroll areas](../../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg)](../../../design/explorer-review/reference/light/58-reveal-tab-focus.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)
