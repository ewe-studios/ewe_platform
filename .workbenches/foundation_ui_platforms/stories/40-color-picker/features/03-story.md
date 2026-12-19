# ColorPicker · Gallery story

<!-- kit-reference-start -->
## Kit reference for ColorPicker

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](../checks/04-acceptance/gallery.feature) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/color_picker_story.rs`.

Page title — **ColorPicker**

Page description — “Choose and preview a color value.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Theme Color | Select a color and preview the resulting value. |
| Color Select | A framed field for forms: the whole field opens the picker, like a Select. |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/17-colorpicker.jpg](../../../design/explorer-review/reference/light/17-colorpicker.jpg) | 1141 × 1399 | 251, 527, 627, 736 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 17-colorpicker](../../../design/explorer-review/reference/light/17-colorpicker.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| ColorPicker | 272 | 61 | 125 | 18 |
| Choose and preview a color value. | 272 | 100 | 245 | 15 |
| Theme Color | 272 | 204 | 92 | 12 |
| Select a color and preview the resulting value. | 272 | 227 | 255 | 11 |
| Accent color | 495 | 291 | 91 | 13 |
| Used for primary actions and highlights. | 496 | 321 | 252 | 14 |
| Color Select | 272 | 580 | 87 | 12 |

</details>

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `enter` | Confirm | Shared | `base/src/color_picker.rs#L27` |
| `escape` | Cancel | Shared | `base/src/color_picker.rs#L28` |

### Preview an accent color

The preview pairs a filled swatch with a monospace hexadecimal value. Each framed Color Select opens across its full width.

```gherkin
Rule: The accent color can be previewed
Scenario: Preview an accent color
  Given the empty Color Select says "Pick a color"
  When I choose a new accent in Theme Color
  Then the swatch and Selected color text describe the same color
  And the empty Color Select still says "Pick a color"
```

### Open ColorPicker from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/17-colorpicker.jpg)

The desktop sidebar places **ColorPicker** at position 17, counting Introduction as the first page.
The filter `picker` returns ColorPicker, DatePicker in that order. Initially it opens ColorPicker.

```gherkin
Rule: The exact ColorPicker title opens the color picker page
Scenario: Choose ColorPicker among matching titles
  Given the sidebar search contains "picker"
  When I choose the row named "ColorPicker"
  Then the highlighted row, heading and status name all read "ColorPicker"
  And the sidebar search still contains "picker"
  And the body shows the ColorPicker example
```

### Live Kit observation on Mac

The page exposes Size: Medium and three color triggers. Identify the swatch and both framed triggers by their positions.

### Initial color and independent fields

In the 1141 × 1399 light image, the Accent color card spans x 478–917 and y 268–510.
A 32-pixel indigo square centers at (885, 311). The larger preview spans x 496–899 and y 355–450.
The footer shows Selected color at the left and #6366F1 at the right.
The first Color Select field repeats #6366F1. The second starts empty.
The [two fields and open palette](../../41-color-select/features/03-story.md#field-and-palette-measurements) have independent values.
Choosing a color in either field leaves the Accent color preview unchanged.

<!-- kit-reference-end -->

## Context

The Kit registers [ColorPickerStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L83) for ColorPicker. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: ColorPicker Gallery story

  Rule: The user can commit a color in the picker example

    Scenario: Commit a color in the picker example
      Given the accent popup previews red-500 over indigo-500
      When I select the previewed swatch
      Then selection updates the committed swatch once
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Commit a color in the picker example | Selection updates the committed swatch once. |

## Scope

Own the example setup and observation needed to commit a color in the picker example. The base and themed features own reusable behavior.

## Laws

L1. The example reports one committed change per swatch selection.

## Invariants

I1. Only a selection changes the committed color.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Theme Color | Center the 440-pixel card. Match the accent square, 96-pixel sample and hexadecimal value. |
| Color Select | Match the leading swatch to the selected color. Keep a muted trailing Caret (ChevronDown) on both populated and empty triggers. |

### Light · Theme Color, Color Select

[![Light · Theme Color, Color Select](../../../design/explorer-review/reference/light/17-colorpicker.jpg)](../../../design/explorer-review/reference/light/17-colorpicker.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Theme Color.** Open. Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [color_picker_story.rs:84](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/color_picker_story.rs#L84-L154)
- **Color Select.** Open. Compare each configured appearance and geometry. Keep names, reading order, hit targets, and focus usable. [color_picker_story.rs:157](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/color_picker_story.rs#L157-L172)
- **Panel controls.** Use the [detailed examples](../checks/04-acceptance/gallery.feature) for control states, order and outcomes. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/color_picker_story.rs#L72)

## Comparison by section

[Measured Kit layout, content, states and exclusions](../checks/04-acceptance/visuals.md)

Start with indigo-500 (#6366F1) in the accent and first field. Leave the second field empty.
Only the accent subscription updates Selected color. Keep all three values when the toolbar changes size.
Exercise each of the 23 [gallery cases](../checks/04-acceptance/gallery.feature) in Local and signed Server modes.

Check the page description separately from section text, reading order and frame measurements. See the [case mapping](../checks/04-acceptance/check.md).
