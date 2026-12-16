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
