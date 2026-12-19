# Clipboard · Themed component

## Context

The themed Clipboard presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

<!-- story-kit-preview-start -->
[![Light theme. Default, With Input](../../../design/explorer-review/reference/light/15-clipboard.jpg)](../../../design/explorer-review/reference/light/15-clipboard.jpg)

Light theme. Default, With Input. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Clipboard Themed component

  Rule: The user can show copy feedback

    Scenario: Show copy feedback
      Given the field contains second
      When I activate its copy action
      Then the feedback confirms second and the input still displays second

    Scenario: Show feedback on the keyboard target
      Given both actions show Copy
      When I press Enter on Copy value
      Then only its leading icon changes to Check
      And the input suffix stays available as Copy
      And the leading icon returns to Copy after two seconds
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Show copy feedback | The feedback confirms second and the input still displays second. |

## Scope

Own the appearance and accessibility needed to show copy feedback. The base contract owns value changes and effects.

## Laws

L1. The confirmation describes the value sent to the writer.

## Invariants

I1. Copy leaves the source text intact.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)

## Independent feedback

Use the [light reference](../../../design/explorer-review/reference/light/15-clipboard.jpg) and [placement checks](../checks/04-acceptance/visuals.md).
