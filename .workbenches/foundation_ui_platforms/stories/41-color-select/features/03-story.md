# ColorSelect · Gallery story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use the two framed fields under Color Select. Only the empty field initially shows “Pick a color”.

[Related Kit page](../../40-color-picker/features/03-story.md) · [Page measurements](../../40-color-picker/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![color select in the Kit gallery, 17-colorpicker with light theme](../../../design/explorer-review/reference/light/17-colorpicker.jpg)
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
