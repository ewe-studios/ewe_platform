# Editor · Themed component

## Context

The themed Editor presents the state the base feature supplies. The [source record](../research/01-source.md) lists the visual references.

<!-- story-kit-preview-start -->
[![Light theme. Code, Decorations, Completions and Options toolbar, Code example](../../../design/explorer-review/reference/light/28-editor.jpg)](../../../design/explorer-review/reference/light/28-editor.jpg)

Light theme. Code, Decorations, Completions and Options toolbar, Code example. See the [gallery images and section notes](03-story.md#kit-sections-and-images).
<!-- story-kit-preview-end -->

## Scenarios

```gherkin
Feature: Editor Themed component

  Rule: The user can show resized editor text

    Scenario: Show resized editor text
      Given a focused editor contains three lines
      When I apply a larger font size
      Then the text grows and the three lines retain their characters
```

## Verbs (actions)

| Action | Effect |
| --- | --- |
| Show resized editor text | The text grows and the three lines retain their characters. |

## Scope

Own the appearance and accessibility needed to show resized editor text. The base contract owns value changes and effects.

## Laws

L1. Font size changes the presentation of the source.

## Invariants

I1. Font changes add no text edit to undo history.

## Verification

Render the case with the configured theme. Compare the output and inspect the accessibility tree where the case specifies it. See the [proposed plan](../plans/02-styled-component.md).

[Kit visual references](../research/01-source.md#reference-images)
