# Label · Themed component

## Context

The themed Label presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

<!-- story-kit-preview-start -->
[![Light theme. Default, Highlighting, Layout, Masked](../../../design/explorer-review/reference/light/39-label.jpg)](../../../design/explorer-review/reference/light/39-label.jpg)

Light theme. Default, Highlighting, Layout, Masked. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Label Themed component

  Rule: The user can hide a masked value

    Scenario: Hide a masked value
      Given masking is enabled for a private label
      When I inspect its display and accessibility name
      Then both omit the private characters
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Hide a masked value | Both omit the private characters. |

## Scope

Own the appearance and accessibility needed to hide a masked value. The base contract owns value changes and effects.

## Laws

L1. A masked label omits the private characters from its accessible name.

## Invariants

I1. Highlighting leaves the source characters intact.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)

## Presentation

Follow the [section measurements](../checks/04-acceptance/visuals.md).
Use blue only for matches. Omit masked values from accessible names.
Replace each character with one bullet. Use Eye for visible values and EyeOff for hidden values.
