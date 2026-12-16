# ColorPicker · Gallery story

## Context

The Kit registers [ColorPickerStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L83) for ColorPicker. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: ColorPicker Gallery story

  Rule: The user can commit a color in the picker example

    Scenario: Commit a color in the picker example
      Given Theme Color previews a swatch that differs from its committed value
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
