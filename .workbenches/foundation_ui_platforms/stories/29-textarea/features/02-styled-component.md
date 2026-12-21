# Textarea · Themed component

## Context

The themed Textarea presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

<!-- story-kit-preview-start -->
[![Light theme. Textarea, No Wrap, Auto Grow, Spell Check, Auto Grow with No Wrap (heading)](../../../design/explorer-review/reference/light/77-textarea.jpg)](../../../design/explorer-review/reference/light/77-textarea.jpg)

Light theme. Textarea, No Wrap, Auto Grow, Spell Check, Auto Grow with No Wrap (heading). See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Textarea Themed component

  Rule: The user can keep wrapped text readable

    Scenario: Keep wrapped text readable
      Given a narrow textarea holds a long sentence
      When I open the field with wrapping enabled
      Then the sentence continues on the next display line and its value stays intact
```

<!-- supplemental-cases-start -->
```gherkin
Feature: Foundation application contracts

  Rule: Turning wrapping on preserves the full text value

    Scenario: Wrap an existing sentence on a narrow text area
      Given a narrow text area contains "The quick brown fox jumps over the lazy dog."
      And wrapping is off and the sentence does not fit on one display line
      When I turn wrapping on
      Then the sentence occupies more than one display line
      And the text value is exactly "The quick brown fox jumps over the lazy dog."
```
<!-- supplemental-cases-end -->

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Keep wrapped text readable | The sentence continues on the next display line and its value stays intact. |

## Scope

Own the appearance and accessibility needed to keep wrapped text readable. The base contract owns value changes and effects.

## Laws

L1. Wrapping preserves the draft and caret offset.

## Invariants

I1. Each example has its own draft.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)


Compare the [eight section layouts](../checks/04-acceptance/visuals.md). No Wrap preserves hard breaks.
Auto Grow stops at five rows. The token editor stops at six. Check both overflow directions separately.
