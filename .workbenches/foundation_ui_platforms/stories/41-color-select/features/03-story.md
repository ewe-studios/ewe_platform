# ColorSelect · Gallery story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use the two framed fields under Color Select. Only the empty field initially shows “Pick a color”.

[Related Kit page](../../40-color-picker/features/03-story.md) · [Page measurements](../../40-color-picker/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![color select in the Kit gallery, 17-colorpicker with light theme](../../../design/explorer-review/reference/light/17-colorpicker.jpg)

### Field and palette measurements

At Medium, each field measures 440 × 32 pixels. The gap measures 12 pixels.
The original image places the fields at x 478–917 with centers at y 660 and 704.
Each 16-pixel swatch centers at x 497. The text starts at x 513. The downward chevron centers near x 899.
The first field shows indigo and #6366F1. The second shows an empty outlined swatch and Pick a color.

In the 953 × 1038 window, both fields move 94 pixels left. Their widths and vertical positions remain unchanged.
The empty field opens a white panel about 290 pixels wide.
Palette precedes hue, saturation, lightness and alpha (HSLA). The active tab has a raised white background.
Each square measures 20 pixels with four pixels between neighbors.
The featured pairs are red, blue, green, yellow, cyan and magenta. Each regular color precedes its lighter partner.
Eleven squares fit across the first row. Light magenta wraps to the left of the next row.
A horizontal divider separates those colors from nine rows of eleven shades each.
Read stone, red, orange, yellow, green, cyan, blue, purple and pink from top to bottom.
Each row runs from dark at the left to light at the right.

[See the scenarios for Color previews preserve the saved value until confirmation](#scenario-reference-1).

A hover preview adds a color square and a hexadecimal field below a divider.
A valid typed color updates the preview. Enter accepts a valid color and closes the panel.
An incomplete value preserves the previous preview. Dragging a slider changes the selected color while the panel stays open.

<!-- shared-kit-end -->

## Context

The Kit registers [ColorPickerStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L83) for ColorPicker. The ColorSelect example uses this shared story. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: ColorSelect Gallery story

  Rule: The user can open the picker from the frame

    Scenario: Open the picker from the frame
      Given the empty field's picker is open from a click on the field label
      When I choose a swatch
      Then only the empty field gains the chosen color
```

<a id="scenario-reference-1"></a>

### Kit reference – Color previews preserve the saved value until confirmation

```gherkin
Rule: Color previews preserve the saved value until confirmation
Scenario: Fill only the empty field
  Given both the accent and first field show #6366F1
  And I open Pick a color
  When I choose the first featured red
  Then the panel closes
  And the lower field shows a red square and #DC2626
  And the accent and first field still show #6366F1

Scenario: Dismiss a blue preview over the red value
  Given the lower field shows #DC2626
  And I preview the fourth featured color #60A5FA
  And I open HSLA
  And the rows read Hue 213, Saturation 94, Lightness 68 and Alpha 100
  When I press Escape
  Then the panel closes
  And the lower field still shows #DC2626
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Open the picker from the frame | Only the empty field gains the chosen color. |

## Scope

Own the example setup and observation needed to open the picker from the frame. The base and themed features own reusable behavior.

## Laws

L1. Choosing a color in the empty field preserves the prefilled example.

## Invariants

I1. A chosen value belongs to its own field.

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).
