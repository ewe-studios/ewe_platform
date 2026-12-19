---

<!-- kit-reference-start -->
## Kit reference for LayoutDirection

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/layout_direction_story.rs`.

Page title — **Layout Direction**

Page description — “Right-to-left layout follows one global direction for the whole app.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Direction | One global setting; components never take a per-instance direction. |
| Arabic Form | — |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Search](../../../design/kit-icons/search.svg) · [ChevronLeft](../../../design/kit-icons/chevron-left.svg) · [ChevronRight](../../../design/kit-icons/chevron-right.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/search.svg" width="24" height="24" alt="Search"> | Search | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-left.svg" width="24" height="24" alt="ChevronLeft"> | ChevronLeft | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/chevron-right.svg" width="24" height="24" alt="ChevronRight"> | ChevronRight | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/40-layout-direction.jpg](../../../design/explorer-review/reference/light/40-layout-direction.jpg) | 1141 × 1399 | 203, 268, 349, 768 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 40-layout-direction](../../../design/explorer-review/reference/light/40-layout-direction.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Layout Direction | 272 | 61 | 176 | 22 |
| Right-to-left layout follows one global direction for the whole app. | 272 | 100 | 472 | 15 |
| Direction | 272 | 156 | 64 | 12 |
| One global setting; components never take a per-instance direction. | 272 | 179 | 379 | 11 |
| Left to right | 567 | 230 | 83 | 15 |
| Switch to Right to Left | 675 | 230 | 142 | 14 |
| Arabic Form | 272 | 321 | 87 | 12 |

</details>

### Reverse the application direction

Keep the Arabic tabs الحساب, الملف الشخصي and الإعدادات in reading order. The direction applies across the entire application.

```gherkin
Rule: Direction changes apply to the application layout
Scenario: Reverse the application direction
  Given the direction reads Left to right
  When I choose Switch to Right to Left
  Then the direction reads Right to left
  And the start edge moves to the right across the gallery
  And the command changes to Switch to Left to Right
```

### Open Layout Direction from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/40-layout-direction.jpg)

The desktop sidebar places **Layout Direction** at position 40, counting Introduction as the first page.
The filter `layout` returns GridLayout, Layout Direction in that order. Initially it opens GridLayout.

```gherkin
Rule: The exact Layout Direction title opens direction examples
Scenario: Choose Layout Direction among matching titles
  Given the sidebar search contains "layout"
  When I choose the row named "Layout Direction"
  Then the highlighted row, heading and status name all read "Layout Direction"
  And the sidebar search still contains "layout"
  And the body shows the Layout Direction example
```

### Live Kit observation on Mac

The action reads Switch to Right to Left. الحساب starts selected. الملف الشخصي and الإعدادات start clear.
الاسم الكامل starts with مرحبا بالعالم. بحث… starts empty. The switch starts on, the slider at 30 and تذكرني off.
The action row includes حفظ, إلغاء and التالي.


### Text by example and state

| Example or state | Exact Kit text |
| --- | --- |
| Arabic Form, heading | الإشعارات |
| Arabic Form, description | تلقي التحديثات حول نشاط حسابك. |
| Arabic Form, volume | مستوى الصوت |

Read the Arabic labels from right to left. Keep the notification description with its heading and the volume label with its control.

<!-- kit-reference-end -->

acceptance-source: backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/layout_direction/spec.rs
acceptance-package: component_explorer
acceptance-target: desktop_headless
---

# LayoutDirection — Story

## Context

Follow a visible example from the component explorer.

The gallery registers [LayoutDirectionStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L106). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L75).

## Verbs (actions)

- Switch the Direction example to right-to-left.

## Scope

Use the controls and examples named below in the component explorer or the linked shared example.

## Laws

- The example places the Arabic form controls in right-to-left order.

## Invariants

- Direction changes preserve the original field values.

## Scenarios

The [eight gallery scenarios](../checks/04-acceptance/gallery.feature) define the steps for both delivery modes.

```gherkin
Rule: The application uses one direction

  Scenario: Switch back to Left to Right
    Given I change the selected tab, both inputs, both choices and the volume
    When I change direction twice without moving focus
    Then the original positions return and all edits remain
    And search retains focus
```

## Gallery acceptance checks

- **Direction**. Switch direction and check the name of the toggle changes to offer the opposite direction. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L83-L114)
- **Arabic Form**. Compare the action order, search prefix and Next arrow. Check that switching direction preserves the Remember option. [Source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/layout_direction_story.rs#L117-L199)

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Arabic Form | Search occupies the input prefix. The Next action uses ChevronRight in left-to-right layout and ChevronLeft in right-to-left layout. Mirror placement with the global direction. |

### Light · Direction, Arabic Form

[![Light · Direction, Arabic Form](../../../design/explorer-review/reference/light/40-layout-direction.jpg)](../../../design/explorer-review/reference/light/40-layout-direction.jpg)

<!-- end Kit sections -->

## Verification

Use the [proposed plan](../plans/03-story.md) and the [source evidence](../research/01-source.md).

- [Kit visual references](../research/01-source.md#reference-images)

[Placement, measurements and visual checks](../checks/04-acceptance/visuals.md)


## Executable specification

| Scenario | Rust test |
| --- | --- |
| Open Layout Direction | `layout_direction::desktop::desktop_local::open_layout_direction` |
| Open Layout Direction | `layout_direction::desktop::desktop_in_process_server::open_layout_direction` |
| Choose Switch to Right to Left | `layout_direction::desktop::desktop_local::switch_to_right_to_left` |
| Choose Switch to Right to Left | `layout_direction::desktop::desktop_in_process_server::switch_to_right_to_left` |
| Enter مرحبا بالعالم in the name field | `layout_direction::desktop::desktop_local::enter_arabic_name` |
| Enter مرحبا بالعالم in the name field | `layout_direction::desktop::desktop_in_process_server::enter_arabic_name` |
| Switch back to Left to Right | `layout_direction::desktop::desktop_local::switch_back_to_left_to_right` |
| Switch back to Left to Right | `layout_direction::desktop::desktop_in_process_server::switch_back_to_left_to_right` |
| Compare the visible headings and descriptions | `layout_direction::desktop::desktop_local::compare_headings_and_descriptions` |
| Compare the visible headings and descriptions | `layout_direction::desktop::desktop_in_process_server::compare_headings_and_descriptions` |
| Read its original controls | `layout_direction::desktop::desktop_local::read_original_controls` |
| Read its original controls | `layout_direction::desktop::desktop_in_process_server::read_original_controls` |
| Inspect التالي | `layout_direction::desktop::desktop_local::inspect_next` |
| Inspect التالي | `layout_direction::desktop::desktop_in_process_server::inspect_next` |
| Inspect the restored التالي | `layout_direction::desktop::desktop_local::inspect_restored_next` |
| Inspect the restored التالي | `layout_direction::desktop::desktop_in_process_server::inspect_restored_next` |
