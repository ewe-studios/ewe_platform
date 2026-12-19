# ColorPicker · Gallery story

## Context

The Kit registers [ColorPickerStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L83) for ColorPicker. The [source record](../research/01-source.md) lists the example and its visual references.

<!-- kit-reference-start -->
## Kit reference for ColorPicker

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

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

[See the scenarios for The accent color can be previewed](#scenario-reference-1).

### Open ColorPicker from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/17-colorpicker.jpg)

The desktop sidebar places **ColorPicker** at position 17, counting Introduction as the first page.
The filter `picker` returns ColorPicker, DatePicker in that order. Initially it opens ColorPicker.

[See the scenarios for The exact ColorPicker title opens the color picker page](#scenario-reference-2).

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

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: ColorPicker in the component gallery

  Background:
    Given a fresh English gallery in Local or signed Server mode

  Rule: Size: Medium precedes Theme Color and Color Select

    Scenario: Open ColorPicker
      Given I am in Components
      When I open ColorPicker
      Then Size: Medium precedes Theme Color and Color Select
      And the 440-pixel card shows Accent color above “Used for primary actions and highlights.”
      And the 32-pixel square and 96-pixel sample match Selected color “#6366F1”
      And the sample has two rounded upper corners clipped inside the result border
      And the first field shows “#6366F1” and the second reads “Pick a color”

  Rule: The popup closes and the accent, sample and value change to "#EF4444"

    Scenario: Choose a different swatch
      Given the accent picker previews red-500
      When I click that swatch
      Then the popup closes and the accent, sample and value change to "#EF4444"
      And the red sample keeps both rounded upper corners and a straight lower edge
      And the fields keep "#6366F1" and “Pick a color”

  Rule: Palette and HSLA open with "#6366F1" in the input

    Scenario: Click the text area of Color Select
      Given the first field contains "#6366F1"
      When I click its text
      Then Palette and HSLA open with "#6366F1" in the input

  Rule: Reopen the first field from its caret. The same picker opens with "#6366F1"

    Scenario: Reopen the first field from its caret
      Given I dismissed the first field's picker with Escape
      When I click that field's caret
      Then the same picker opens with "#6366F1"

  Rule: The popup closes and only the first field changes to "#22C55E"

    Scenario: Choose a different form color
      Given the first form picker is open
      When I choose green-500
      Then the popup closes and only the first field changes to "#22C55E"

  Rule: Change the size from start to the selected size. The toolbar shows the selected size

    Scenario Outline: Change the size from <start> to <choice>
      Given the current size is <start>
      And the accent and fields hold "#6366F1", "#22C55E" and "#FF0000" respectively
      When I choose <choice>
      Then the toolbar reads "Size: <choice>"
      And the accent square measures <side> pixels on each side
      And both fields measure 440 pixels wide and <height> pixels high
      And each field swatch measures <swatch> pixels on each side
      And the accent square stays centered beside the combined label and help lines
      And the accent and fields retain "#6366F1", "#22C55E" and "#FF0000" respectively

      Examples:
        | start  | choice | side | height | swatch |
        | Medium | Large  | 44   | 44     | 20     |
        | Large  | Small  | 20   | 24     | 14     |
        | Small  | XSmall | 16   | 20     | 12     |
        | XSmall | Medium | 32   | 32     | 16     |

  Rule: Read the page description. It says “Choose and preview a color value.”

    Scenario: Read the page description
      Given ColorPicker is open
      When I read the page description
      Then it says “Choose and preview a color value.”

  Rule: The page title reads “ColorPicker”

    Scenario: Compare the visible headings and section descriptions
      Given ColorPicker is open
      When I read the headings
      Then the page title reads “ColorPicker”
      And each section has this text
        | Heading      | Description |
        | Theme Color  | Select a color and preview the resulting value. |
        | Color Select | A framed field for forms: the whole field opens the picker, like a Select. |

  Rule: The title precedes the page description and size control

    Scenario: Check the reading order
      Given ColorPicker is open
      When I follow the page from top to bottom
      Then the title precedes the page description and size control
      And Theme Color follows the size control and precedes Color Select
      And each heading precedes its description and frame without overlap

  Rule: Both frames share a left edge and width

    Scenario: Measure the section frames
      Given ColorPicker is open
      When I compare the two outlined section frames
      Then both frames share a left edge and width
      And the size control aligns with the upper frame's right edge
      And Color Select starts 48 pixels below the upper frame
      And each frame aligns with its heading and description
      And each frame centers its content horizontally with a 17-pixel top inset

  Rule: The second field starts 12 pixels below the first and has no assigned color

    Scenario: Inspect the second Color Select
      Given both fields measure 440 by 32 pixels
      When I compare their contents
      Then the second field starts 12 pixels below the first and has no assigned color
      And its outlined square precedes “Pick a color”
      And both fields end with one muted ChevronDown each

  Rule: Palette precedes HSLA with twelve featured colors above nine rows of eleven shades

    Scenario: Open the blank Color Select
      Given the second field is empty
      When I click its placeholder
      Then Palette precedes HSLA with twelve featured colors above nine rows of eleven shades
      And the squares measure 20 by 20 pixels
      And no preview or hexadecimal input appears yet

  Rule: Hue, Saturation, Lightness and Alpha replace the palette without committing a color

    Scenario: Switch the blank picker to HSLA
      Given the blank picker shows Palette without a selected color
      When I choose HSLA
      Then Hue, Saturation, Lightness and Alpha replace the palette without committing a color

  Rule: The popup preview and hexadecimal input show "#EF4444"

    Scenario: Hover over a red swatch
      Given the open accent picker shows "#6366F1"
      When I hover over red-500
      Then the popup preview and hexadecimal input show "#EF4444"
      And the trigger and large sample stay "#6366F1" during hover

  Rule: The trigger and large sample still show "#6366F1"

    Scenario: Leave the red swatch
      Given the accent popup previews red-500 over committed indigo
      When I move the pointer to the Palette tab
      Then the trigger and large sample still show "#6366F1"

  Rule: The popup closes and the accent and first field remain "#6366F1"

    Scenario: Dismiss the preview with Escape
      Given the accent popup previews "#EF4444"
      When I press Escape
      Then the popup closes and the accent and first field remain "#6366F1"
      And the second field stays empty

  Rule: The active input reads "#FF0000"

    Scenario: Edit the red preview
      Given red-500 reveals the hexadecimal input in the blank picker
      When I replace the preview with "#FF0000"
      Then the active input reads "#FF0000"

  Rule: The popup closes and only the previously empty field receives "#FF0000"

    Scenario: Commit #FF0000
      Given the blank picker's active input reads "#FF0000"
      When I press Enter
      Then the popup closes and only the previously empty field receives "#FF0000"

  Rule: The input retains "#FF0000" if it filters invalid characters

    Scenario: Attempt an invalid hexadecimal edit
      Given the reopened second field contains "#FF0000"
      When I try to replace FF with GG
      Then the input retains "#FF0000" if it filters invalid characters
      And an input that defers validation shows the complete draft "#GG0000"

  Rule: The second field retains "#FF0000" and both other colors retain "#6366F1"

    Scenario: Submit #GG0000
      Given I attempted to replace FF with GG in the second field after committing "#FF0000"
      When I press Enter
      Then the second field retains "#FF0000" and both other colors retain "#6366F1"
```

<!-- gallery-cases-end -->

```gherkin
Feature: ColorPicker Gallery story

  Rule: The user can commit a color in the picker example

    Scenario: Commit a color in the picker example
      Given the accent popup previews red-500 over indigo-500
      When I select the previewed swatch
      Then selection updates the committed swatch once
```

<a id="scenario-reference-1"></a>

### Kit reference – The accent color can be previewed

```gherkin
Rule: The accent color can be previewed
Scenario: Preview an accent color
  Given the empty Color Select says "Pick a color"
  When I choose a new accent in Theme Color
  Then the swatch and Selected color text describe the same color
  And the empty Color Select still says "Pick a color"
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact ColorPicker title opens the color picker page

```gherkin
Rule: The exact ColorPicker title opens the color picker page
Scenario: Choose ColorPicker among matching titles
  Given the sidebar search contains "picker"
  When I choose the row named "ColorPicker"
  Then the highlighted row, heading and status name all read "ColorPicker"
  And the sidebar search still contains "picker"
  And the body shows the ColorPicker example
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

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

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
- **Panel controls.** Use the [detailed examples](#scenarios) for control states, order and outcomes. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/color_picker_story.rs#L72)

## Comparison by section

[Measured Kit layout, content, states and exclusions](../checks/04-acceptance/visuals.md)

Start with indigo-500 (#6366F1) in the accent and first field. Leave the second field empty.
Only the accent subscription updates Selected color. Keep all three values when the toolbar changes size.
Exercise each of the 23 [gallery cases](#scenarios) in Local and signed Server modes.

Check the page description separately from section text, reading order and frame measurements. See the [case mapping](../checks/04-acceptance/check.md).
