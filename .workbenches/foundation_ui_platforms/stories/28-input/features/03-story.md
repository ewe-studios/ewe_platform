# Input · Gallery story

## Context

The Kit registers [InputStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L102) for Input. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: Input Gallery story

  Rule: The user can compare raw and formatted text

    Scenario: Compare raw and formatted text
      Given the Phone mask example is open
      When I type 4155550123
      Then the two readouts distinguish the digits from the formatted value
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare raw and formatted text | The two readouts distinguish the digits from the formatted value. |

## Scope

Own the example setup and observation needed to compare raw and formatted text. The base and themed features own reusable behavior.

## Laws

L1. The raw and formatted readouts describe the same field.

## Invariants

I1. Formatting preserves the raw value.

## Kit sections and images

[Detailed acceptance scenarios](../checks/04-acceptance/gallery.feature) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Default and Content type | Close clears a populated clearable field. The password toggle uses Eye while masked and EyeOff while revealed. |
| Prefix and suffix and Composed states | Small Search leads the search examples. Info ends the help examples. Keep Close separate from Info on the populated enabled row. |
| Atomic inline tokens | Use SquareTerminal for commands, Image for images, Sparkles for skills and AtSign for people when the token shows an icon. Preserve identity through edits. |

### Light · Default, States, Content type, Alignment heading and description

[![Light · Default, States, Content type, Alignment heading and description](../../../design/explorer-review/reference/light/36-input-visual-only.jpg)](../../../design/explorer-review/reference/light/36-input-visual-only.jpg)

### Light · Prefix and suffix fields, Composed states, Currency, Phone mask, Mask pattern, Validation, Clear on Escape heading and description

[![Light · Prefix and suffix fields, Composed states, Currency, Phone mask, Mask pattern, Validation, Clear on Escape heading and description](../../../design/explorer-review/reference/light/36-input-visual-only-page2.jpg)](../../../design/explorer-review/reference/light/36-input-visual-only-page2.jpg)

### Light · Focused value readout, Custom appearance, Context menu, Text color, Atomic inline tokens, List, Completion

[![Light · Focused value readout, Custom appearance, Context menu, Text color, Atomic inline tokens, List, Completion](../../../design/explorer-review/reference/light/36-input-visual-only-page3.jpg)](../../../design/explorer-review/reference/light/36-input-visual-only-page3.jpg)

<!-- end Kit sections -->

## Verification

Run the case in the preview and detail where available. Record each result for Local and signed Server modes. See the [proposed plan](../plans/03-story.md).

## Named acceptance checks

- **Default.** Recorded as verified. Enter a draft and verify that its clear action returns the prompt. [input_story.rs:480](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L480-L492)
  - [x] **Size control.** All four choices change the measured height.
- **States.** Recorded as verified. Compare the readonly, disabled, and invalid fields. Verify which fields accept edits. [input_story.rs:495](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L495-L514)
  - [x] **Size and state controls.** All four sizes apply to disabled, read-only and password fields.
- **Content type.** Recorded as verified. Check the keyboard hint for each configured content type. [input_story.rs:517](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L517-L524)
- **Alignment.** Open. Compare each alignment with the same input text. [input_story.rs:527](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L527-L547)
  - [x] **Size control.** All four choices change the measured height.
- **Prefix and suffix.** Open. Verify that both slots remain visible while typing changes only the value. [input_story.rs:550](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L550-L571)
- **Composed states.** Recorded as verified. Try the adjacent actions in each displayed field state. [input_story.rs:574](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L574-L601)
- **Currency.** Recorded as verified. Compare the formatted currency with its underlying digits. [input_story.rs:604](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L604-L610)
  - [x] **Size control.** All four choices change the measured height.
- **Phone mask.** Recorded as verified. Enter 4155550123 and compare (415)-555-0123 with the unmasked digits. [input_story.rs:613](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L613-L624)
  - [x] **Size control.** All four choices change the measured height.
- **Mask pattern.** Recorded as verified. Type into the configured mask and verify that separators appear in their fixed positions. [input_story.rs:627](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L627-L638)
  - [x] **Size control.** All four choices change the measured height.
- **Validation.** Recorded as verified. Enter an invalid value and inspect the retained value and error state. [input_story.rs:641](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L641-L644)
  - [x] **Size control.** All four choices change the measured height.
- **Clear on Escape.** Recorded as verified. Press Escape in the configured input and check for an empty value. [input_story.rs:647](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L647-L654)
  - [x] **Size control.** All four choices change the measured height.
- **Focused value.** Recorded as verified. Move focus between the examples and inspect the value display. [input_story.rs:657](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L657-L665)
- **Custom appearance.** Open. Inspect the plain field and verify that its text remains editable. [input_story.rs:668](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L668-L686)
  - [x] **Size control.** All four choices change the measured height.
- **Context menu.** Recorded as verified. Open the input menu and verify that actions use the field's selection. [input_story.rs:689](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L689-L701)
  - [x] **Size control.** All four choices change the measured height.
  - [x] **Named choices.** The [menu check](../../../checks/desktop-input-review/check.md#additional-field-examples) verifies each action and focus return.
- **Text color.** Open. Compare the configured foreground with the default field. [input_story.rs:704](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L704-L711)
  - [x] **Size control.** All four choices change the measured height.
- **Atomic inline tokens.** Recorded as verified. Move through a token and verify selection treats it as a unit. [input_story.rs:713](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L713-L715)
- **List.** Open. Open the input list and verify that items can receive selection. [input_story.rs:717](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L717-L729)
  - [x] **Size control.** All four choices change the measured height.
- **Completion.** Recorded as verified. Enter a matching prefix and select a completion. [input_story.rs:732](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L732-L735)
- **Panel controls.** Use the [detailed examples](../checks/04-acceptance/gallery.feature) for control states, order and outcomes. [Kit render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/input_story.rs#L467)
