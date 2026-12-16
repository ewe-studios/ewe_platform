# Input · Gallery story

## Context

The Kit registers [InputStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L102) for Input. The [source record](../research/01-source.md) lists the example and its visual references.

## Scenarios

```gherkin
Feature: Input Gallery story

  Rule: The user can compare raw and formatted text

    Scenario: Compare raw and formatted text
      Given the Phone mask example is open
      When I type 4155550198
      Then the readouts show (415)-555-0198 and 4155550198
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Compare raw and formatted text | The readouts show (415)-555-0198 and 4155550198. |

## Scope

Own the order, descriptions, starting values and interactions for all 18 sections. The base and themed features own reusable behavior.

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

Use the [visual specification](../checks/04-acceptance/visuals.md) for all 18 sections.
Run the [24 gallery cases](../checks/04-acceptance/gallery.feature) in each mode.
The revised checks await execution. Earlier results do not verify these cases.
